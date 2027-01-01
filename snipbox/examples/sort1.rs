fn sort_words(word: &mut [String], sort: &Option<String>) {
    match sort.as_deref() {
        Some("-name") => word.sort_by(|a: &String, b: &String| b.cmp(a)),
        Some("length") => word.sort_by(|a: &String, b: &String| a.len().cmp(&b.len())),
        _ => word.sort_by(|a: &String, b: &String| a.cmp(b)),
    }
}

fn main() {
    let mut words: Vec<String> = ["pear", "fig", "banana", "apple"]
        .map(String::from)
        .to_vec();

    for sort in [None, Some("-name".to_string()), Some("length".to_string())] {
        sort_words(&mut words, &sort);
        println!("{sort:?}: {words:?}");
    }
}
