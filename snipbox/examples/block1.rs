use std::time::{Duration, Instant};

use argon2::Argon2;
use argon2::password_hash::PasswordHasher;
use argon2::password_hash::phc::PasswordHash;
use tokio::task::JoinHandle;

fn slow_hash(password: &str) -> String {
    let argon2: Argon2 = Argon2::default();
    let hash: PasswordHash = argon2.hash_password(password.as_bytes()).unwrap();
    hash.to_string()
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let start: Instant = Instant::now();
    let _ticker: JoinHandle<()> = tokio::spawn(async move {
        loop {
            println!("tick {} ms", start.elapsed().as_millis());
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    });
    tokio::time::sleep(Duration::from_millis(250)).await;

    println!("--- A: hash on the async thread ---");
    let hash_a: String = slow_hash("hunter42");
    println!("A done at {} ms", start.elapsed().as_millis());
    tokio::time::sleep(Duration::from_millis(250)).await;

    println!("--- B: hash inside spawn_blocking ---");
    let hash_b: String = tokio::task::spawn_blocking(|| slow_hash("hunter42"))
        .await
        .unwrap();
    println!("B done at {} ms", start.elapsed().as_millis());

    println!("{} {}", hash_a.len(), hash_b.len());
}
