use std::io::Write;
use std::net::{TcpListener, TcpStream};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    println!("listening on 127.0.0.1:7878");

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();
        let peer = stream.peer_addr().unwrap();
        println!("someone connected from {peer}");

        stream.write_all(b"hello from a backend\n").unwrap();
    }
}
