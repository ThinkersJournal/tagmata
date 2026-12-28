// SPDX-License-Identifier: MIT OR Apache-2.0
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tagmata::{Identity, http};

#[test]
fn about_is_json_that_gives_back_every_character() {
    let controls: String = (0u8..0x20).map(char::from).collect();
    let text: &'static str = format!("{controls} \"q\" back\\slash é 日 \u{7f}\u{2028}").leak();
    let reply = http::about(&Identity::new(text, "1.2.3", "about"));
    assert_eq!(
        (reply.status, reply.content_type),
        (200, "application/json")
    );
    let parsed: serde_json::Value = serde_json::from_str(&reply.body).unwrap();
    assert_eq!(
        parsed,
        serde_json::json!({"name": text, "version": "1.2.3", "about": "about"})
    );
}

#[test]
fn health_says_ok_or_failing() {
    let ok = http::health(true);
    assert_eq!((ok.status, ok.content_type), (200, "application/json"));
    assert_eq!(ok.body, r#"{"status":"ok"}"#);
    let failing = http::health(false);
    assert_eq!(
        (failing.status, failing.content_type),
        (503, "application/json")
    );
    assert_eq!(failing.body, r#"{"status":"failing"}"#);
}

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// Built first and run directly: killing `cargo run` would leave the server running.
#[test]
fn the_hello_server_answers_about_and_health() {
    let built = Command::new(env!("CARGO"))
        .args(["build", "--quiet", "--locked", "--package", "tagmata"])
        .args(["--example", "http_hello", "--message-format", "json"])
        .output()
        .unwrap();
    assert!(built.status.success());
    let program = String::from_utf8(built.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find_map(|message| message["executable"].as_str().map(str::to_owned))
        .unwrap();
    let mut server = Server(
        Command::new(program)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut address = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut address)
        .unwrap();
    let connect = || {
        let stream = TcpStream::connect(address.trim()).unwrap();
        // A server that hangs fails the test instead of hanging it.
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        stream
    };
    let request = |method: &str, path: &str| {
        let mut stream = connect();
        write!(stream, "{method} {path} HTTP/1.1\r\nhost: hello\r\n\r\n").unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        reply
    };
    let get = |path: &str| request("GET", path);
    let about = get("/about");
    assert!(about.starts_with("HTTP/1.1 200 "));
    assert!(
        about.ends_with(
            &http::about(&Identity::new(
                "tagmata",
                env!("CARGO_PKG_VERSION"),
                env!("CARGO_PKG_DESCRIPTION"),
            ))
            .body
        )
    );
    assert!(get("/health").ends_with(r#"{"status":"ok"}"#));
    assert!(get("/other").starts_with("HTTP/1.1 404 "));
    for method in ["HEAD", "POST"] {
        let refused = request(method, "/health");
        assert!(refused.starts_with("HTTP/1.1 404 "));
        assert!(refused.ends_with("\r\n\r\n"));
    }

    // Malformed, oversized and unfinished requests: the server closes them and goes on answering.
    let huge = format!("GET /health HTTP/1.1\r\nx: {}\r\n\r\n", "a".repeat(65536));
    for bad in [
        &b"\xff\xfe\r\n\r\n"[..],
        huge.as_bytes(),
        b"GET /health HTTP/1.1\r\n",
    ] {
        let mut stream = connect();
        // The server may close before it has read everything, so neither call has to succeed.
        let _ = stream.write_all(bad);
        let _ = stream.shutdown(Shutdown::Write);
        let _ = stream.read_to_end(&mut Vec::new());
        assert!(get("/health").ends_with(r#"{"status":"ok"}"#));
    }
    let silent = connect();
    assert!(get("/health").ends_with(r#"{"status":"ok"}"#));
    drop(silent);
}
