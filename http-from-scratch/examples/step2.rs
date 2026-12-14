use std::io::Write;
use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();

    let mut count = 0;

    loop {
        println!("waiting for client #{}...", count + 1);

        let (mut stream, peer) = listener.accept().unwrap();
        count += 1;
        println!("client #{count} connected from {peer}");
        let reply = format!("you are visitor #{count}\n");

        stream.write_all(reply.as_bytes()).unwrap();
    }
}
