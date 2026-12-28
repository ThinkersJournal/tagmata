# tagmata

Common building blocks for the Ant suite: one source for a program's name, version and about text, and a shared exit-code convention.

## Install

`cargo add tagmata`, and for the test helpers `cargo add --dev tagmata --features check`. Take 0.0.2 or newer:
0.0.0 is an empty placeholder.

## Hello

`Identity` is the name, version and `description` from **your** `Cargo.toml`. Without a `description`,
`identity!()` does not compile. `Exit` is 0 ok, 1 failure, 2 usage.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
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
`content_type` and a `body`, so any server can send it. `/about` shows your version to whoever can reach it, so route it only where that is wanted.

The server below uses the standard library alone. It answers only `GET`, serves one connection at a time and waits
two seconds for each read, so it is a hello and not a server for the open internet: use your own HTTP server there.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;
use tagmata::http;

const ID: tagmata::Identity = tagmata::identity!();

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    println!("{}", listener.local_addr()?);
    for stream in listener.incoming() {
        // A bad connection ends itself, not the server.
        let _ = stream.and_then(answer);
    }
    Ok(())
}

fn answer(mut stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    // No more than 8 KiB of a request is read.
    let mut lines = BufReader::new((&stream).take(8192)).lines();
    let request = lines.next().transpose()?.unwrap_or_default();
    // Read the headers too: closing with unread input resets the connection.
    loop {
        match lines.next().transpose()? {
            Some(line) if line.is_empty() => break,
            Some(_) => {}
            None => return Ok(()),
        }
    }
    let mut words = request.split(' ');
    let reply = match (words.next(), words.next()) {
        (Some("GET"), Some("/about")) => http::about(&ID),
        (Some("GET"), Some("/health")) => http::health(true),
        _ => http::Reply {
            status: 404,
            content_type: "text/plain",
            body: String::new(),
        },
    };
    write!(
        stream,
        "HTTP/1.1 {} \r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        reply.status,
        reply.content_type,
        reply.body.len(),
        reply.body
    )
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

The card is a TOML file with a `sentence` string; its other keys are not read:

```toml
sentence = "A stand-in Ant for tagmata's tests."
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
    tagmata::check::exit_table(
        include_str!("../docs/REFERENCE.md"),
        "Exit statuses",
        &Status::CODES,
    )
    .unwrap();
}
```

The heading may be of any level. The first table under it, before the next heading, is read: a header row, the
`|---|` line, then one row per code.

```markdown
## Exit statuses

| Code | Meaning |
|---|---|
| 0 | done |
| 1 | failure |
| 2 | usage |
| 3 | CI is red |
```

The code is the first cell of each row, with or without backticks. Only the set of codes is checked, not what a
row says about them.

Rust 1.89 or newer. Licence: MIT OR Apache-2.0.

Project: <https://github.com/ThinkersJournal/tagmata>
