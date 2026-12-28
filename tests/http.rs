use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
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
    let get = |path: &str| {
        let mut stream = TcpStream::connect(address.trim()).unwrap();
        write!(stream, "GET {path} HTTP/1.1\r\nhost: hello\r\n\r\n").unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        reply
    };
    let about = get("/about");
    assert!(about.starts_with("HTTP/1.1 200 "), "{about}");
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
}
