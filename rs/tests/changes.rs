//! A request that changes something is sent once, whatever comes back.
//!
//! The parity cases compare what the binary says of a failure with what the
//! TypeScript says, and which requests went out. Here is the rest: answers
//! the binary cannot report in the TypeScript's words. Before the first such
//! request it hands the invocation back; after it, never: the JavaScript
//! would do the same change a second time. The service is a listener of
//! this test on 127.0.0.1; `bun` is a stand-in that says `JS:`, and
//! that it is version 1.4.0.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};

/// Runs the binary against a service that gives these answers, each on a
/// connection of its own, and then closes its port. Returns the output and
/// the bodies of the requests.
fn run(name: &str, answers: &[&str], args: &[&str]) -> (Output, Vec<String>) {
    let dir = std::env::temp_dir().join(format!("qqdocs-changes-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let write = |file: &str, text: &str| -> PathBuf {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    };
    write("pkg/package.json", "{\"name\":\"qqdocs\",\"version\":\"0.0.0\"}");
    write("pkg/bin/qqdocs.ts", "#!/usr/bin/env bun\n");
    write("pkg/src/index.ts", &std::fs::read_to_string(repo.join("src/index.ts")).unwrap());
    write("pkg/node_modules/yargs/package.json", "{\"name\":\"yargs\",\"version\":\"18.2.1\"}");
    let bun = write("bin/bun", "#!/bin/sh\n[ \"$*\" = --version ] && echo 1.4.0 || echo \"JS:$*\"\n");
    std::fs::set_permissions(bun, std::fs::Permissions::from_mode(0o755)).unwrap();
    for sub in ["home/.qqdocs", "cwd"] {
        std::fs::create_dir_all(dir.join(sub)).unwrap();
    }

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let answers: Vec<String> = answers.iter().map(|answer| answer.to_string()).collect();
    let bodies = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&bodies);
    if answers.is_empty() {
        drop(listener);
    } else {
        std::thread::spawn(move || {
            let mut listener = Some(listener);
            let last = answers.len() - 1;
            for (at, text) in answers.into_iter().enumerate() {
                let (stream, _) = listener.as_ref().unwrap().accept().unwrap();
                if at == last {
                    // Before the answer, so that a next request is refused for certain.
                    listener = None;
                }
                let mut reader = BufReader::new(stream);
                let (mut line, mut length) = (String::new(), 0);
                while reader.read_line(&mut line).unwrap() > 2 {
                    if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap();
                    }
                    line.clear();
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                seen.lock().unwrap().push(String::from_utf8(body).unwrap());
                let mut stream = reader.into_inner();
                stream.write_all(text.as_bytes()).unwrap();
            }
        });
    }
    let output = Command::new(env!("CARGO_BIN_EXE_qqdocs"))
        .args(args)
        .current_dir(dir.join("cwd"))
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", dir.join("bin").display()))
        .env("HOME", dir.join("home"))
        .env("TZ", "UTC")
        .env("LC_ALL", "en_US.UTF-8")
        .env("TENCENT_DOCS_TOKEN", "fake-token")
        .env("QQDOCS_PACKAGE_ROOT", dir.join("pkg"))
        .env("QQDOCS_PARITY_MCP_URL", format!("http://127.0.0.1:{port}/openapi/mcp"))
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let bodies = bodies.lock().unwrap().clone();
    (output, bodies)
}

fn json(status: &str, body: &str) -> String {
    format!("HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
}

fn structured(value: &str) -> String {
    json("200 OK", &format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{{\"structuredContent\":{value}}}}}"))
}

const ID: &str = "dFzLAbBjFuBr";

#[test]
fn nothing_goes_back_once_a_change_is_out() {
    let odd = [
        ("redirect", "HTTP/1.1 302 Found\r\nLocation: https://example.invalid/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()),
        ("redirect-to-no-address", "HTTP/1.1 307 X\r\nLocation: ftp://127.0.0.1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()),
        ("half-a-character", structured("{\"title\":\"\\ud83d\"}")),
        ("own-to-string", structured("{\"file_id\":{\"toString\":1},\"title\":\"t\"}")),
    ];
    for (name, answer) in &odd {
        let (output, bodies) = run(name, &[answer], &["create", "A document"]);
        let (stdout, stderr) = (String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(!stdout.contains("JS:"), "{name}: handed back: {output:?}");
        assert_eq!(output.status.code(), Some(1), "{name}: {output:?}");
        assert!(stderr.contains("a request that may have changed something was sent"), "{name}: {stderr}");
        assert_eq!(bodies.len(), 1, "{name}: {bodies:?}");
    }
}

/// The parity cases have the words of the bun they run with; older ones have
/// others (`FetchWords` in src/spoken.rs).
#[test]
fn a_closed_connection_in_the_words_of_the_installed_bun() {
    let (output, bodies) = run("closed", &["HTTP/1.1 200 OK\r\nContent-"], &["cp", ID]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("\nTypeError: The socket connection was closed unexpectedly."), "{stderr}");
    assert!(stderr.contains("  code: \"ECONNRESET\"\n") && stderr.contains("at async fetchWithRetry ("), "{stderr}");
    assert_eq!((output.status.code(), bodies.len()), (Some(1), 1), "{output:?}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("JS:"), "{output:?}");
}

#[test]
fn a_connection_refused_after_the_first_change_does_not_go_back() {
    let copied = structured("{\"id\":\"copy00000001\",\"title\":\"Copy\",\"url\":\"u\"}");
    let (output, bodies) = run("refused-later", &[&copied], &["cp", ID, "--title", "Mine"]);
    assert!(!String::from_utf8_lossy(&output.stdout).contains("JS:"), "{output:?}");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(bodies.len(), 1, "{bodies:?}");
    assert!(bodies[0].contains("manage.copy_file"));
}

#[test]
fn before_the_first_change_it_goes_back() {
    // Nobody listens: not a byte has left.
    let (output, bodies) = run("refused-at-once", &[], &["create", "A document"]);
    assert_eq!((String::from_utf8_lossy(&output.stdout).contains("JS:"), bodies.len()), (true, 0), "{output:?}");
    // The search for a title only reads, and its failure is the JavaScript's.
    let (output, bodies) = run("search-fails", &[&json("403 Forbidden", "no")], &["rename", "Plan", "New"]);
    assert_eq!((String::from_utf8_lossy(&output.stdout).contains("JS:"), bodies.len()), (true, 1), "{output:?}");
    assert!(bodies[0].contains("manage.search_file"));
}
