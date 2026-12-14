use std::io::{self, BufRead, Read, Write};
use std::net::TcpStream;

fn main() {
    let mut stream = TcpStream::connect("127.0.0.1:7878").unwrap();
    println!("connected to {}", stream.peer_addr().unwrap());

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let message = format!("{line}\n");

        if stream.write_all(message.as_bytes()).is_err() {
            println!("server closed the connection");
            break;
        }

        let mut buf = [0u8; 1024];
        match stream.read(&mut buf) {
            Ok(0) => {
                println!("server closed the connection");
                break;
            }
            Ok(n) => println!("server says: {}", String::from_utf8_lossy(&buf[..n])),
            Err(e) => {
                println!("connection error: {e}");
                break;
            }
        }
    }
}
