use std::collections::HashMap;

fn main() {
    let lines = [
        "Host: 127.0.0.1:7878",
        "Content-Type: application/json",
        "banana",
        "content-type: text/plain",
    ];

    let mut headers: HashMap<String, String> = HashMap::new();

    for line in lines {
        match line.split_once(':') {
            Some((name, value)) => {
                headers.insert(name.to_lowercase(), value.trim().to_string());
            }
            None => println!("not a header: {line}"),
        }
    }

    println!("count {}", headers.len());
    println!("{:?}", headers.get("host"));
    println!("{:?}", headers.get("Host"));
    println!("{:?}", headers.get("content-type"));
}
