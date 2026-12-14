use std::io::{Read, Write};
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("listening on 127.0.0.1:7878");
    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        let mut buf = [0u8; 1024];
        let n = stream.read(&mut buf).unwrap();

        let received = &buf[..n];
        println!("got {n} bytes: {:?}", String::from_utf8_lossy(received));

        let reply = format!("you sent {n} bytes\n");
        stream.write_all(reply.as_bytes()).unwrap();
    }
}
