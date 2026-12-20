use std::time::Duration;
use tokio::time::sleep;

async fn client(name: &str, second: u64) {
    println!("{name}: start");
    sleep(Duration::from_secs(second)).await;
    println!("{name}: done");
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    tokio::join!(client("A", 3), client("B", 1));
}
