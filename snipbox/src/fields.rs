use serde::Deserialize;

const EMAIL_MAX_LENGTH: usize = 254;
const TITLE_MAX_CHARS: usize = 100;
const PASSWORD_MIN_LENGTH: usize = 8;
const PASSWORD_MAX_LENGTH: usize = 128;

#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct Email(String);

impl Email {
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

impl TryFrom<String> for Email {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let text: String = text.trim().to_lowercase();

        if text.is_empty() || text.len() > EMAIL_MAX_LENGTH {
            return Err("email must be 1 to 254 bytes long");
        }

        if text.chars().any(char::is_whitespace) {
            return Err("email must not contain spaces");
        }

        let Some((local, domain)) = text.split_once('@') else {
            return Err("email must contain @");
        };

        if local.is_empty() || domain.contains('@') {
            return Err("email needs text before a single @");
        }

        if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
            return Err("email domain must look like example.com");
        }

        Ok(Email(text))
    }
}

#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct SnippetTitle(String);

impl SnippetTitle {
    pub fn into_string(self) -> String {
        self.0
    }
}

impl TryFrom<String> for SnippetTitle {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text.trim().is_empty() {
            return Err("title must not be blank");
        }

        let chars: usize = text.chars().count();
        if chars > TITLE_MAX_CHARS {
            return Err("title must be at most 100 characters");
        }

        if text.chars().any(char::is_control) {
            return Err("title must not contain tabs or new lines");
        }

        Ok(SnippetTitle(text))
    }
}

pub struct Password(String);

impl Password {
    pub fn into_string(self) -> String {
        self.0
    }
}

impl TryFrom<String> for Password {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let length: usize = text.len();
        if !(PASSWORD_MIN_LENGTH..=PASSWORD_MAX_LENGTH).contains(&length) {
            return Err("password must be 8 to 128 bytes long");
        }

        Ok(Password(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_email_parses() {
        let email: Email = Email::try_from(String::from("a@b.co")).unwrap();
        assert_eq!(email.as_str(), "a@b.co");
    }

    #[test]
    fn bad_emails_are_rejected() {
        let bad: [&str; 8] = [
            "", "ab.co", "@b.co", "a@@b.co", "a@b", "a@.co", "a@b.", "a b@c.co",
        ];
        for text in bad {
            let result: Result<Email, &'static str> = Email::try_from(String::from(text));
            assert!(result.is_err(), "{text:?} should be rejected");
        }
    }

    #[test]
    fn too_long_email_is_rejected() {
        let text: String = format!("{}@b.co", "a".repeat(250));
        let result: Result<Email, &'static str> = Email::try_from(text);
        assert!(result.is_err());
    }

    #[test]
    fn good_titles_parse() {
        let titles: [String; 3] = [
            String::from("Hello world"),
            String::from("नमस्ते 🦀"),
            "字".repeat(100),
        ];
        for text in titles {
            let result: Result<SnippetTitle, &'static str> = SnippetTitle::try_from(text.clone());
            assert!(result.is_ok(), "{text:?} should parse");
        }
    }

    #[test]
    fn bad_titles_are_rejected() {
        let titles: [String; 5] = [
            String::new(),
            String::from("   "),
            String::from("line one\nline two"),
            String::from("a\tb"),
            "a".repeat(101),
        ];
        for text in titles {
            let result: Result<SnippetTitle, &'static str> = SnippetTitle::try_from(text.clone());
            assert!(result.is_err(), "{text:?} should be rejected");
        }
    }
    #[test]
    fn email_is_trimmed_and_lowercased() {
        let email: Email = Email::try_from(String::from("  A@X.Com ")).unwrap();
        assert_eq!(email.as_str(), "a@x.com");
    }
}
