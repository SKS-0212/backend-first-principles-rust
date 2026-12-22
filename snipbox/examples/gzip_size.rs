use flate2::Compression;
use flate2::write::GzEncoder;
use serde::Serialize;
use std::io::Write;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct User {
    id: u64,
    full_name: String,
    bio: Option<String>,
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn main() {
    let first = [
        "Asha", "Ravi", "Meera", "Sachin", "Priya", "Arjun", "Neha", "Kabir", "Zoya", "Vikram",
    ];
    let last = [
        "Sharma", "Patel", "Iyer", "Khan", "Das", "Reddy", "Gupta", "Nair", "Joshi", "Mehta",
    ];

    // 100 users, every full name is different
    let mut users = Vec::new();
    for l in last {
        for f in first {
            users.push(User {
                id: 1000 + users.len() as u64,
                full_name: format!("{f} {l}"),
                bio: None,
            });
        }
    }

    let json = serde_json::to_vec(&users).unwrap();
    let binary = postcard::to_stdvec(&users).unwrap();

    println!("{} users", users.len());
    println!("json:          {} bytes", json.len());
    println!("binary:        {} bytes", binary.len());
    println!("json + gzip:   {} bytes", gzip(&json).len());
    println!("binary + gzip: {} bytes", gzip(&binary).len());
}
