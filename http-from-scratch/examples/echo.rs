use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("listening on 127.0.0.1:7878");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let peer = stream.peer_addr().unwrap();
        println!("client connected from: {peer}");

        let mut buf = [0u8; 1024];
        loop {
            match stream.read(&mut buf) {
                Ok(0) => {
                    println!("client {peer} left");
                    break;
                }
                Ok(n) => {
                    let received = &buf[..n];
                    if let Err(e) = stream.write_all(received) {
                        eprintln!("client {peer} error: {e}");
                        break;
                    }
                }
                Err(e) => {
                    eprintln!("client {peer} error: {e}");
                    break;
                }
            }
        }
    }
}
