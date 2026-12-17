use std::hash::{DefaultHasher, Hash, Hasher};

pub fn make_etag(body: &str) -> String {
    let mut hasher = DefaultHasher::new();
    body.hash(&mut hasher);
    let number = hasher.finish();
    format!("\"{}\"", number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_body_gives_the_same_etag() {
        assert_eq!(make_etag("hello"), make_etag("hello"));
    }

    #[test]
    fn different_body_gives_a_different_etag() {
        assert_ne!(make_etag("hello"), make_etag("hello!"));
    }

    #[test]
    fn etag_is_wrapped_in_quotes() {
        let etag = make_etag("hello");
        assert!(etag.starts_with('"') && etag.ends_with('"'));
    }
}
