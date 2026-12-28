#[derive(Debug)]
struct CountryCode(String);

impl TryFrom<String> for CountryCode {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let text: String = text.trim().to_uppercase();

        if text.len() != 2 || !text.chars().all(|c: char| c.is_ascii_uppercase()) {
            return Err("country code mut be 2 letters, like IN");
        }

        Ok(CountryCode(text))
    }
}

fn main() {
    let inputs: [&str; 4] = ["IN", " in", "In", "India"];
    for input in inputs {
        let result: Result<CountryCode, &'static str> = CountryCode::try_from(String::from(input));
        println!("{input:?} -> {result:?}");
    }
}
