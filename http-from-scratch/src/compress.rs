use flate2::Compression;
use flate2::write::GzEncoder;
use std::io::{self, Write};

pub fn gzip(text: &str) -> io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(text.as_bytes())?;
    let packed = encoder.finish()?;
    Ok(packed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::read::GzDecoder;
    use std::io::Read;

    #[test]
    fn repeated_text_gets_much_smaller() {
        let text = "hello ".repeat(20_000);
        let packed = gzip(&text).unwrap();
        println!("{} bytes became {}", text.len(), packed.len());
        assert!(packed.len() < text.len() / 100);
    }

    #[test]
    fn unpacking_gives_the_same_text_back() {
        let packed = gzip("hello server").unwrap();
        let mut text = String::new();
        GzDecoder::new(&packed[..])
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "hello server");
    }

    #[test]
    fn very_short_text_gets_bigger() {
        assert!(gzip("hi").unwrap().len() > 2);
    }
}
