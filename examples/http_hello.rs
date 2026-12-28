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
