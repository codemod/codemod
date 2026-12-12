#![cfg(unix)]

use std::convert::Infallible;
use std::fs;
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::process::{Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use hyper::service::{make_service_fn, service_fn};
use hyper::{Body, Response, Server, StatusCode};
use serde_json::json;

const PACKAGE: &str = "next/13/new-link";
const LOOKUP: &str = "/codemods/downloadLink";
const ARCHIVE: &str = "/package.tar.gz";

fn archive(recipe: bool) -> Vec<u8> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        flate2::Compression::default(),
    ));
    let config: &[u8] = if recipe {
        br#"{"engine":"recipe","name":"next/13/new-link","version":"1.0.0","names":["child"]}"#
    } else {
        br#"{"engine":"jscodeshift","name":"next/13/new-link","version":"1.0.0"}"#
    };
    let mut header = tar::Header::new_gnu();
    header.set_size(config.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    tar.append_data(&mut header, ".codemodrc.json", config)
        .unwrap();
    tar.into_inner().unwrap().finish().unwrap()
}

#[derive(Clone, Copy, Default)]
struct Faults {
    lookup: &'static [u16],
    archive: &'static [u16],
    empty_archive: bool,
    recipe: bool,
}

async fn run(faults: Faults) -> (Output, String, [usize; 2], bool) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let counts = Arc::new([AtomicUsize::new(0), AtomicUsize::new(0)]);
    let requests = counts.clone();
    let archive = if faults.empty_archive {
        Vec::new()
    } else {
        archive(faults.recipe)
    };
    let link = format!("{url}{ARCHIVE}?signature=not-for-stderr");
    let server = tokio::spawn(Server::from_tcp(listener).unwrap().serve(make_service_fn(
        move |_| {
            let requests = requests.clone();
            let link = link.clone();
            let archive = archive.clone();
            async move {
                Ok::<_, Infallible>(service_fn(move |request| {
                    let (count, statuses, body) = match request.uri().path() {
                        LOOKUP => {
                            assert!(
                                request.uri().query() == Some("name=next%2F13%2Fnew-link")
                                    || faults.recipe && request.uri().query() == Some("name=child"),
                                "{request:?}"
                            );
                            (
                                0,
                                faults.lookup,
                                json!({"link": link}).to_string().into_bytes(),
                            )
                        }
                        ARCHIVE => (1, faults.archive, archive.clone()),
                        "/api/v1/registry/packages/next/13/new-link" => {
                            let body = json!({
                                "id": "fixture",
                                "name": PACKAGE,
                                "is_legacy": true,
                                "versions": {}
                            });
                            return std::future::ready(Ok(Response::new(Body::from(
                                body.to_string(),
                            ))));
                        }
                        // A bare name is looked up in the official scope
                        // first; there is no `@codemod` package here.
                        "/api/v1/registry/packages/@codemod/next/13/new-link" => {
                            let mut response = Response::new(Body::from("{}"));
                            *response.status_mut() = StatusCode::NOT_FOUND;
                            return std::future::ready(Ok(response));
                        }
                        path => panic!("unexpected request: {path}"),
                    };
                    let attempt = requests[count].fetch_add(1, Ordering::Relaxed);
                    let status = statuses.get(attempt).copied().unwrap_or(200);
                    let mut response = Response::new(if status == 200 {
                        Body::from(body)
                    } else {
                        Body::from("no available server")
                    });
                    *response.status_mut() = StatusCode::from_u16(status).unwrap();
                    std::future::ready(Ok::<_, Infallible>(response))
                }))
            }
        },
    )));

    let root = tempfile::tempdir().unwrap();
    let npx = root.path().join("npx");
    // Stand in for the legacy CLI: confirm it got an extracted local
    // package and return the output of a real no-op dry run.
    fs::write(
        &npx,
        "#!/bin/sh\nset -eu\n: > \"$LEGACY_TEST_STARTED\"\n\
         test \"$1\" = --yes && test \"$2\" = codemod@legacy\n\
         test -f \"$3/.codemodrc.json\"\nprintf '[]\\n'\n",
    )
    .unwrap();
    fs::set_permissions(&npx, fs::Permissions::from_mode(0o755)).unwrap();
    let started = root.path().join("started");
    let output = tokio::process::Command::new(env!("CARGO_BIN_EXE_codemod"))
        .args(["run", PACKAGE, "--dry-run", "--no-interactive"])
        .current_dir(root.path())
        .stdin(Stdio::null())
        .env("PATH", root.path())
        .env("CI", "1")
        .env("NO_COLOR", "1")
        .env("DO_NOT_TRACK", "1")
        .env("HOME", root.path())
        .env("XDG_CONFIG_HOME", root.path())
        .env("XDG_DATA_HOME", root.path())
        .env("NO_PROXY", "127.0.0.1")
        .env("CODEMOD_REGISTRY_URL", &url)
        .env("CODEMOD_LEGACY_BACKEND_URL", &url)
        .env("LEGACY_TEST_STARTED", &started)
        .env_remove("CODEMOD_AUTH_TOKEN")
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(std::time::Duration::from_secs(20), output)
        .await
        .expect("CLI timed out")
        .unwrap();
    server.abort();
    (
        output,
        url,
        [
            counts[0].load(Ordering::Relaxed),
            counts[1].load(Ordering::Relaxed),
        ],
        started.exists(),
    )
}

#[tokio::test]
async fn both_legacy_requests_retry_and_a_real_noop_can_succeed() {
    let (output, _, requests, started) = run(Faults {
        lookup: &[503],
        archive: &[503],
        ..Faults::default()
    })
    .await;
    assert!(output.status.success(), "{:?}", output);
    assert_eq!(requests, [2, 2]);
    assert!(started);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Dry run summary"), "{stdout}");
    assert!(stdout.contains("0 files"), "{stdout}");
}

#[tokio::test]
async fn persistent_legacy_lookup_error_fails_without_starting_the_runner() {
    let (output, url, requests, started) = run(Faults {
        lookup: &[503; 4],
        ..Faults::default()
    })
    .await;
    assert_eq!(requests, [4, 0]);
    assert_failure(&output, started);
    let stderr = error_text(&output);
    assert!(
        stderr
            .replace(' ', "")
            .contains(&format!("{url}{LOOKUP}?name=next%2F13%2Fnew-link")),
        "{stderr}"
    );
    assert!(stderr.contains("HTTP 503, 4 attempts"), "{stderr}");
    assert!(stderr.contains("no available server"), "{stderr}");
}

#[tokio::test]
async fn legacy_archive_4xx_is_not_retried_and_does_not_show_the_signed_query() {
    let (output, url, requests, started) = run(Faults {
        archive: &[403],
        ..Faults::default()
    })
    .await;
    assert_eq!(requests, [1, 1]);
    assert_failure(&output, started);
    let stderr = error_text(&output);
    assert!(stderr.contains(&format!("{url}{ARCHIVE}")), "{stderr}");
    assert!(stderr.contains("HTTP 403, 1 attempt"), "{stderr}");
    assert!(!stderr.contains("not-for-stderr"), "{stderr}");
}

#[tokio::test]
async fn an_empty_legacy_archive_is_not_a_successful_noop() {
    let (output, url, requests, started) = run(Faults {
        empty_archive: true,
        ..Faults::default()
    })
    .await;
    assert_eq!(requests, [1, 1]);
    assert_failure(&output, started);
    let stderr = error_text(&output);
    assert!(stderr.contains(&format!("{url}{ARCHIVE}")), "{stderr}");
    assert!(stderr.contains("HTTP 200, 1 attempt"), "{stderr}");
    assert!(stderr.contains("invalid archive"), "{stderr}");
}

#[tokio::test]
async fn a_legacy_recipe_cannot_run_without_its_children() {
    let (output, url, requests, started) = run(Faults {
        lookup: &[200, 503, 503, 503, 503],
        recipe: true,
        ..Faults::default()
    })
    .await;
    assert_eq!(requests, [5, 1]);
    assert_failure(&output, started);
    let stderr = error_text(&output);
    assert!(
        stderr.contains(&format!("{url}{LOOKUP}?name=child")),
        "{stderr}"
    );
    assert!(stderr.contains("HTTP 503, 4 attempts"), "{stderr}");
}

fn assert_failure(output: &Output, started: bool) {
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(!started, "{output:?}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("Running codemod"), "{stdout}");
    assert!(!stdout.contains("Dry run summary"), "{stdout}");
}

fn error_text(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr)
        .split_whitespace()
        .filter(|word| *word != "│")
        .collect::<Vec<_>>()
        .join(" ")
}
