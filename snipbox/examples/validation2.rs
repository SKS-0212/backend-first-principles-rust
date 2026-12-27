use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(try_from = "i64")]
struct Age(u8);

impl TryFrom<i64> for Age {
    type Error = &'static str;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if !(0..=150).contains(&value) {
            return Err("age must be 0 to 150");
        }
        Ok(Age(value as u8))
    }
}

#[derive(Debug, Deserialize)]
struct Person {
    name: String,
    age: Age,
}

fn main() {
    let good: Result<Person, serde_json::Error> =
        serde_json::from_str(r#"{"name": "Asha", "age": 30}"#);
    let bad: Result<Person, serde_json::Error> =
        serde_json::from_str(r#"{"name": "Ravi", "age": 200}"#);
    println!("{good:?}");
    println!("{}", bad.unwrap_err());
}
