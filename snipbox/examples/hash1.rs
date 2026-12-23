use std::time::{Duration, Instant};

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};

fn main() {
    let argon2: Argon2 = Argon2::default();
    let password: &[u8] = b"hunter42";

    let start: Instant = Instant::now();
    let hash1: PasswordHash = argon2.hash_password(password).unwrap();
    let took: Duration = start.elapsed();
    println!("hash 1: {hash1}");
    println!("took: {took:?}");

    let hash2: PasswordHash = argon2.hash_password(password).unwrap();
    println!("hash 2: {hash2}");

    let right: bool = argon2.verify_password(password, &hash1).is_ok();
    let wrong: bool = argon2.verify_password(b"hunter43", &hash1).is_ok();

    println!("right password: {right}");
    println!("wrong password: {wrong}");
}
