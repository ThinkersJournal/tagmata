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
