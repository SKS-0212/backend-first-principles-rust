mod request;

use std::io::{Read, Write};
use std::net::TcpListener;

const CORS_HEADERS: &str = "Access-Control-Allow-Origin: http://127.0.0.1:7878\r\n\
    Access-Control-Allow-Methods: GET, POST, PUT, PATCH, DELETE\r\n\
    Access-Control-Allow-Headers: Content-Type\r\n";

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("listening on http://127.0.0.1:7878");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        let mut data: Vec<u8> = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    println!("read {n} bytes");
                    data.extend_from_slice(&buf[..n]);
                }
                Err(e) => {
                    eprintln!("read error: {e}");
                    break;
                }
            };

            if request::is_complete(&data) {
                break;
            }
        }

        if !request::is_complete(&data) {
            continue;
        }

        println!("--- {} bytes ---", data.len());
        let text = String::from_utf8_lossy(&data);
        let (head, request_body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
        let (first_line, header_text) = head.split_once("\r\n").unwrap_or((head, ""));

        let (status, body) = match (
            request::parse_request_line(first_line),
            request::parse_headers(header_text),
        ) {
            (Some(request), Some(_)) if request.method == "OPTIONS" => {
                println!("OPTIONS {}", request.path);
                ("200 OK", String::new())
            }
            (Some(request), Some(header)) => {
                println!("{} {} {}", request.method, request.path, request.version);
                println!("Content-Length: {:?}", header.get("content-length"));
                println!("request body: {} bytes", request_body.len());
                (
                    "200 OK",
                    format!(
                        "you asked of {} using {}, body: {}",
                        request.path, request.method, request_body
                    ),
                )
            }
            _ => ("400 Bad Request", "bad request".to_string()),
        };

        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n{CORS_HEADERS}Connection: close\r\n\r\n{body}",
            body.len()
        );

        if let Err(e) = stream.write_all(response.as_bytes()) {
            eprintln!("write error: {e}");
        }
    }
}
