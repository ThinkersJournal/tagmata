# tagmata

Common building blocks for the Ant suite: one source for a program's name, version and about text, and a shared exit-code convention.

## Hello

`Identity` is the name, version and `description` from **your** `Cargo.toml`. `Exit` is 0 ok, 1 failure, 2 usage.

```rust
const ID: tagmata::Identity = tagmata::identity!();

fn main() -> std::process::ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("{ID}");
        return tagmata::Exit::Ok.into();
    }
    println!("usage: hello --version\n{}", ID.about());
    tagmata::Exit::Usage.into()
}
```

`name()`, `version()` and `about()` are `&'static str` and `const`, for whatever else shows about text:
an MCP `serverInfo`, an HTTP `/about` handler or your argument parser. tagmata depends on none of them.

## About and health over HTTP

`http::about(&ID)` is 200 with `{"name":…,"version":…,"about":…}`. `http::health(healthy)` is 200 `{"status":"ok"}`
or 503 `{"status":"failing"}`; what counts as healthy is yours to decide. Each is a `Reply` with a `status`, a
`content_type` and a `body`, so any server can send it. With the standard library alone:

```rust
use std::io::{BufRead, BufReader, Write};
use tagmata::http;

const ID: tagmata::Identity = tagmata::identity!();

fn main() -> std::io::Result<()> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    println!("{}", listener.local_addr()?);
    for stream in listener.incoming() {
        let mut stream = stream?;
        let mut lines = BufReader::new(&stream).lines();
        let request = lines.next().transpose()?.unwrap_or_default();
        // Read the headers too: closing with unread input resets the connection.
        for line in lines {
            if line?.is_empty() {
                break;
            }
        }
        let reply = match request.split(' ').nth(1) {
            Some("/about") => http::about(&ID),
            Some("/health") => http::health(true),
            _ => http::Reply {
                status: 404,
                content_type: "text/plain",
                body: "not found".into(),
            },
        };
        write!(
            stream,
            "HTTP/1.1 {} \r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            reply.status,
            reply.content_type,
            reply.body.len(),
            reply.body
        )?;
    }
    Ok(())
}
```

## One sentence in three places

The feature `check` (for tests only) fails when your README tagline, your Cargo `description` and the `sentence`
in `easyants-card.toml` are not the same text. In `[dev-dependencies]`, enable `features = ["check"]`, then:

```rust,ignore
#[test]
fn one_sentence() {
    tagmata::check::one_sentence(
        env!("CARGO_PKG_DESCRIPTION"),
        include_str!("../README.md"),
        Some(include_str!("../easyants-card.toml")), // None if you have no card
    )
    .unwrap();
}
```

The tagline is the first paragraph under the README's first `# ` heading, badge and comment lines skipped, its lines
joined with a space. The comparison is exact, final full stop included.

## Exit codes of your own, and the docs table

`exit_codes!` declares an enum that knows all its codes, so a new variant cannot be left out of the check.
With `features = ["check"]`, `check::exit_table` fails unless the table under the named heading lists exactly those codes:

```rust,ignore
tagmata::exit_codes! {
    pub enum Status { Done = 0, Failure = 1, Usage = 2, CiRed = 3 }
}

#[test]
fn documented() {
    tagmata::check::exit_table(include_str!("../docs/REFERENCE.md"), "Exit statuses", &Status::CODES).unwrap();
}
```

The code is the first cell of each row. Only the set of codes is checked, not what a row says about them.

Rust 1.89 or newer. Licence: MIT OR Apache-2.0.

Project: <https://github.com/ThinkersJournal/tagmata>
