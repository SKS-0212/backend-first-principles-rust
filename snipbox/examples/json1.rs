use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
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
    println!("{json}");

    let back: User = serde_json::from_str(&json).unwrap();
    println!("{back:?}");

    let result = serde_json::from_str::<User>(r#"{ "id": "42", "full_name": "Sachin" }"#);
    println!("{result:?}");

    let result = serde_json::from_str::<User>(r#"{ "id": 42, "fullName": "Sachin" }"#);
    println!("{result:?}");
}
