mod request;

use std::io::{Read, Write};
use std::net::TcpListener;
fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("listening on http://127.0.0.1:7878");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        let mut buf = [0u8; 4096];
        let n = match stream.read(&mut buf) {
            Ok(0) => continue,
            Ok(n) => n,
            Err(e) => {
                eprintln!("read error: {e}");
                continue;
            }
        };

        println!("--- {n} bytes ---");
        let text = String::from_utf8_lossy(&buf[..n]);
        let first_line = text.split("\r\n").next().unwrap_or("");

        let (status, body) = match request::parse_request_line(first_line) {
            Some(request) => {
                println!("{} {} {}", request.method, request.path, request.version);
                (
                    "200 OK",
                    format!("you asked of {} using {}", request.path, request.method),
                )
            }
            None => ("400 Bad Request", "bad request".to_string()),
        };

        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );

        if let Err(e) = stream.write_all(response.as_bytes()) {
            eprintln!("write error: {e}");
        }
    }
}
