use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct User {
    id: u64,
    full_name: String,
    bio: Option<String>,
}

fn main() {
    let user = User {
        id: 42,
        full_name: "Sachin".to_string(),
        bio: None,
    };

    let json = serde_json::to_string(&user).unwrap();
    let binary = postcard::to_stdvec(&user).unwrap();

    println!("json: {} bytes", json.len());
    println!("binary: {} bytes", binary.len());

    println!("{binary:?}");

    let back: User = postcard::from_bytes(&binary).unwrap();
    println!("{back:?}");
}
