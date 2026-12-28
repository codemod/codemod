//! HTTP through reqwest and rustls, with the system's certificates.

use std::collections::HashMap;
use std::error::Error;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, Method, Url};
use serde::{Deserialize, Serialize};
use tokio::runtime::Runtime;

use crate::{answer, answers, failure, message, pending, read, settle};

/// The body follows the message's line.
#[derive(Deserialize)]
struct Request {
    method: String,
    url: String,
    headers: Vec<(String, String)>,
    redirects: Redirects,
    /// Durations are in nanoseconds; 0 is no limit.
    timeout_ns: u64,
    connect_timeout_ns: u64,
    /// The longest wait for more of the response.
    read_timeout_ns: u64,
    /// The most bytes a response may have; 0 is no limit.
    max_body: u64,
    /// Decode compressed bodies, and ask servers for them.
    decode: bool,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
enum Redirects {
    Follow,
    /// A redirect is the response.
    Stop,
    /// A redirect to another origin is the response.
    SameOrigin,
}

/// The body follows the message's line.
#[derive(Serialize)]
struct Response {
    status: u16,
    /// Where the response came from, after redirects.
    url: String,
    headers: Vec<(String, String)>,
}

#[derive(Serialize)]
struct Unreachable {
    error: String,
    /// What is behind the error, from the outside in.
    causes: Vec<String>,
    timed_out: bool,
    too_large: bool,
}

static RUNTIME: LazyLock<Result<Runtime, String>> = LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_name("codemod-http")
        .enable_all()
        .build()
        .map_err(|e| e.to_string())
});

type Settings = (Redirects, u64, u64, bool);

/// A client for each combination of what is set on clients, not requests, so
/// that connections are used again.
static CLIENTS: LazyLock<Mutex<HashMap<Settings, Client>>> = LazyLock::new(Default::default);

fn client(settings: Settings) -> reqwest::Result<Client> {
    let mut clients = CLIENTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(client) = clients.get(&settings) {
        return Ok(client.clone());
    }
    let (redirects, connect_timeout, read_timeout, decode) = settings;
    let mut builder = Client::builder().redirect(match redirects {
        Redirects::Follow => Policy::default(),
        Redirects::Stop => Policy::none(),
        Redirects::SameOrigin => Policy::custom(|attempt| {
            let first = attempt.previous().first().map(Url::origin);
            if first.is_some_and(|first| first != attempt.url().origin()) {
                attempt.stop()
            } else if attempt.previous().len() > 10 {
                attempt.error("too many redirects")
            } else {
                attempt.follow()
            }
        }),
    });
    if !decode {
        builder = builder.no_gzip().no_brotli().no_deflate().no_zstd();
    }
    if connect_timeout > 0 {
        builder = builder.connect_timeout(Duration::from_nanos(connect_timeout));
    }
    if read_timeout > 0 {
        builder = builder.read_timeout(Duration::from_nanos(read_timeout));
    }
    let client = builder.build()?;
    clients.insert(settings, client.clone());
    Ok(client)
}

/// Start a request, and return the handle of its answer. One that
/// nobody wants any more ends.
pub(crate) fn send(input: &[u8]) -> u64 {
    let started = read::<Request>(input).and_then(|(request, body)| {
        let runtime = RUNTIME.as_ref().map_err(String::clone)?;
        Ok((runtime, request, body.to_vec()))
    });
    match started {
        Ok((runtime, request, body)) => {
            let handle = pending();
            runtime.spawn(async move {
                let answer = tokio::select! {
                    done = exchange(request, body) => match done {
                        Ok((response, body)) => message(&response, &body),
                        Err(why) => message(&why, &[]),
                    },
                    () = unwanted(handle) => return,
                };
                settle(handle, answer);
            });
            handle
        }
        Err(why) => answer(|| failure(why)),
    }
}

/// Ends when an answer was forgotten.
pub(crate) async fn unwanted(handle: u64) {
    while answers().contains_key(&handle) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn exchange(request: Request, body: Vec<u8>) -> Result<(Response, Vec<u8>), Unreachable> {
    let method = Method::from_bytes(request.method.as_bytes()).map_err(|e| unusable(&e))?;
    let client = client((
        request.redirects,
        request.connect_timeout_ns,
        request.read_timeout_ns,
        request.decode,
    ))
    .map_err(|e| unreachable(&e))?;
    let mut builder = client.request(method, &request.url);
    for (name, value) in &request.headers {
        builder = builder.header(name, value);
    }
    if !body.is_empty() {
        builder = builder.body(body);
    }
    if request.timeout_ns > 0 {
        builder = builder.timeout(Duration::from_nanos(request.timeout_ns));
    }
    let mut response = builder.send().await.map_err(|e| unreachable(&e))?;
    let head = Response {
        status: response.status().as_u16(),
        url: response.url().to_string(),
        headers: response
            .headers()
            .iter()
            .map(|(name, value)| {
                let value = String::from_utf8_lossy(value.as_bytes()).into_owned();
                (name.to_string(), value)
            })
            .collect(),
    };
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| unreachable(&e))? {
        if request.max_body > 0 && (body.len() + chunk.len()) as u64 > request.max_body {
            return Err(Unreachable {
                error: format!("the response is larger than {} bytes", request.max_body),
                causes: Vec::new(),
                timed_out: false,
                too_large: true,
            });
        }
        body.extend_from_slice(&chunk);
    }
    Ok((head, body))
}

fn unreachable(error: &reqwest::Error) -> Unreachable {
    Unreachable {
        timed_out: error.is_timeout(),
        ..unusable(error)
    }
}

fn unusable(error: &dyn Error) -> Unreachable {
    let mut causes = Vec::new();
    let mut next = error.source();
    while let Some(cause) = next {
        causes.push(cause.to_string());
        next = cause.source();
    }
    Unreachable {
        error: error.to_string(),
        causes,
        timed_out: false,
        too_large: false,
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use super::*;

    const ZIPPED: &[u8] = &[
        0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 3, 0xcb, 0x48, 0xcd, 0xc9, 0xc9, 7, 0, 0x86, 0xa6, 0x10,
        0x36, 5, 0, 0, 0,
    ];

    /// What a client gets from a server that labels its body as gzip, and
    /// what it asked for.
    fn exchanged(decode: bool) -> (Vec<u8>, String) {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap();
        let answering = std::thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            let mut asked = Vec::new();
            let mut byte = [0];
            while !asked.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).unwrap();
                asked.push(byte[0]);
            }
            let head = format!(
                "HTTP/1.1 200 OK\r\ncontent-encoding: gzip\r\ncontent-length: {}\r\n\r\n",
                ZIPPED.len()
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(ZIPPED).unwrap();
            String::from_utf8(asked).unwrap()
        });
        let request = Request {
            method: "GET".into(),
            url: format!("http://{address}/"),
            headers: Vec::new(),
            redirects: Redirects::Follow,
            timeout_ns: 0,
            connect_timeout_ns: 0,
            read_timeout_ns: 0,
            max_body: 0,
            decode,
        };
        let runtime = RUNTIME.as_ref().unwrap();
        let Ok((_, body)) = runtime.block_on(exchange(request, Vec::new())) else {
            panic!("no response")
        };
        (body, answering.join().unwrap())
    }

    #[test]
    fn bodies_are_decoded_unless_they_are_wanted_as_sent() {
        let (body, asked) = exchanged(true);
        assert_eq!(body, b"hello");
        assert!(asked.contains("accept-encoding: "));
        let (body, asked) = exchanged(false);
        assert_eq!(body, ZIPPED);
        assert!(!asked.contains("accept-encoding: "));
    }
}
