fn main() {
    let words: [&str; 4] = ["hello", "नमस्ते", "🦀", "a\tb"];

    for word in words {
        let bytes: usize = word.len();
        let chars: usize = word.chars().count();
        let has_control: bool = word.chars().any(char::is_control);
        let blank: bool = word.trim().is_empty();
        println!("{word:?}: {bytes} bytes, {chars} chars, control: {has_control}, blank: {blank}");
    }

    let spaces: &str = " ";
    println!("{spaces:?}: blank: {}", spaces.trim().is_empty())
}
