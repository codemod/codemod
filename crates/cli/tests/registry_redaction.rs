//! A custom registry URL may carry credentials (`http://user:secret@host`).
//! Whatever the CLI prints (progress lines, `--verbose` logs, retry
//! messages, error reports and their cause chains) must never show them.
use std::io::{Read, Write};
use std::process::{Command, Output};

/// Built at run time so no secret-shaped string is in the source.
fn password() -> String {
    ["review", "-pw-", "7731"].concat()
}

fn codemod(home: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_codemod"))
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .env("XDG_CACHE_HOME", home.join(".cache"))
        .env("DISABLE_ANALYTICS", "true")
        .env("CODEMOD_NO_AUTO_UPDATE", "1")
        .env_remove("RUST_LOG")
        .env_remove("CODEMOD_REGISTRY_URL")
        .output()
        .expect("runs")
}

fn assert_no_credentials(output: &Output, address: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!output.status.success(), "{stdout}\n{stderr}");
    assert!(
        stderr.contains(address) || stdout.contains(address),
        "the registry is named somewhere: {stdout}\n{stderr}"
    );
    for leaked in [password().as_str(), "alice:", "alice@"] {
        assert!(
            !stderr.contains(leaked) && !stdout.contains(leaked),
            "{leaked} leaked:\n{stdout}\n{stderr}"
        );
    }
}

/// Duet's review test: `codemod run` against a registry nobody listens on.
#[test]
fn review_verbose_run_does_not_print_registry_credentials() {
    let home = tempfile::tempdir().unwrap();
    // Nothing listens there, so the run fails after the lookup is logged.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = closed.local_addr().unwrap();
    drop(closed);
    let registry = format!("http://alice:{}@{address}", password());
    let output = codemod(
        home.path(),
        &[
            "--disable-analytics",
            "--verbose",
            "run",
            "@acme/review-pkg",
            "--registry",
            &registry,
            "--dry-run",
        ],
    );
    assert_no_credentials(&output, &address.to_string());
}

/// `codemod search --verbose` against a registry that answers, but only with
/// 503s: every retry is logged, then the final error is reported.
#[test]
fn verbose_search_retries_do_not_print_registry_credentials() {
    let home = tempfile::tempdir().unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut head = Vec::new();
            let mut buffer = [0u8; 1024];
            while !head.windows(4).any(|window| window == b"\r\n\r\n") {
                match stream.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(read) => head.extend_from_slice(&buffer[..read]),
                }
            }
            let body = "unavailable";
            let _ = write!(
                stream,
                "HTTP/1.1 503 Unavailable\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let registry = format!("http://alice:{}@{address}", password());
    let output = codemod(
        home.path(),
        &[
            "--verbose",
            "search",
            "legacy",
            "logger",
            "--registry",
            &registry,
        ],
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("503"), "{stderr}");
    assert_no_credentials(&output, &address.to_string());
}
