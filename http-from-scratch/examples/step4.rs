use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("listening on http://127.0.0.1:7878");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        let mut buf = [0u8; 1024];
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
        for line in text.split_inclusive("\r\n") {
            println!("{line:?}");
        }

        let body = "hello from my own HTTP server\n";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        if let Err(e) = stream.write_all(response.as_bytes()) {
            eprintln!("write error: {e}");
        }
    }
}
