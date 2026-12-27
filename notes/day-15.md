# FP Day 15: validation, part 1 (parse, don't validate)

Video: [9. Validations and transformations for backend engineers](https://www.youtube.com/watch?v=qedj_JjjL-U), 0:00 to about 21:00. The second half (transformations) is day 16.

Today `snipbox` got two types that **can't hold bad data**: `Email` and `SnippetTitle`. They live in `snipbox/src/fields.rs`.

## Three kinds of validation

| Kind | Question it asks | Signup example | Needs outside knowledge? |
|---|---|---|---|
| Type | Is it the right kind of value? | `age` is a number, not `"twenty"` | no |
| Syntactic | Does it have the right shape? | an email looks like `a@b.co`; a password is 8 to 128 bytes | no, the text alone is enough |
| Semantic | Does the value make sense? | a birth date isn't in the future; the email isn't taken yet | yes: today's date, other fields, the database |

Rule of thumb: if the string alone is enough to check it, it's syntactic. If you need anything else, it's semantic.

**Where:** both frontend and backend. The frontend check is for the user (instant red text). The backend check is the real one, because anyone can skip the frontend with curl or Postman. `/signup` doesn't even need a login.

**Status code:** broken JSON (`{"email": `) is **400**. JSON that reads fine but breaks a rule is **422**.

## Parse, don't validate

```rust
fn is_valid_email(text: &str) -> bool                       // validate
fn parse_email(text: String) -> Result<Email, &'static str> // parse
```

Both can check the same rules. The difference is what the caller holds afterwards:

- After `is_valid_email`, the caller still holds a plain `String`. The `true` is forgotten, so every later function has to trust it or check it again.
- After `parse_email`, the caller holds an `Email`. The compiler makes them handle the `Err`, and any function that takes an `Email` knows the check already happened.

### How Rust makes a bad value impossible

```rust
pub struct Email(String);   // the struct is public, the String inside is private
```

Outside `fields.rs`, nobody can write `Email(String::from("junk"))`:

```
error[E0603]: tuple struct constructor `Email` is private
```

The only way in is `TryFrom`, the standard "try to turn X into me, this can fail" trait:

```rust
impl TryFrom<String> for Email {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        // ... the rules ...
        Ok(Email(text))
    }
}
```

## `Email`

| Rule | Check |
|---|---|
| 1 to 254 bytes | `text.is_empty() \|\| text.len() > EMAIL_MAX_LENGTH` |
| no spaces | `text.chars().any(char::is_whitespace)` |
| has an `@` | `let Some((local, domain)) = text.split_once('@') else { return Err(..) };` |
| text before one single `@` | `local.is_empty() \|\| domain.contains('@')` |
| domain like `example.com` | `!domain.contains('.') \|\| domain.starts_with('.') \|\| domain.ends_with('.')` |

`let Some(..) = .. else { .. };` takes the two parts out if `split_once` found an `@`. If it found none (`None`), the `else` block runs, and it must leave the function.

These rules are deliberately simple. The full email standard is huge, and the only real proof that an email works is sending a mail to it.

### The bug I made first

My first rule 5 was `if !domain.ends_with(".com")`. The test `good_email_parses` failed on `a@b.co`, and the rule would also reject `gmail.in`, `uni.ac.uk` and `rust-lang.org`. It also let `a@.com` through. The bad-email test passed only by luck: `a@b`, `a@.co` and `a@b.` were rejected for not ending in `.com`, not for the real reason. Lesson: a test that passes can still pass for the wrong reason.

## Parsing at the door: `#[serde(try_from = "String")]`

```rust
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct Email(String);

#[derive(Deserialize)]
struct NewAccount {
    email: Email,      // was String
    password: String,
}
```

The attribute tells serde: read this field as a `String`, then run my `TryFrom`. If that fails, the whole JSON parse fails. axum's `Json` extractor uses serde, so a bad email never reaches `signup`:

```
Failed to deserialize the JSON body into the target type: email: email must contain @ at line 1 column 21
```

- `Failed to deserialize ...` is axum: the JSON was fine, a value broke a rule, so **422**.
- `email:` is serde: which field failed.
- `email must contain @` is my own message from `try_from`.

Inside `signup`, `new.email.as_str()` is used for the "already taken" check, and `new.email.into_string()` gives the `String` back to store. Login still takes a plain `String`: a bad email there just gets the usual 401.

## `SnippetTitle`

Rules: not blank, at most 100 **characters**, no tabs or new lines.

```rust
if text.trim().is_empty() { .. }               // blank
let chars: usize = text.chars().count();       // characters, not bytes
if chars > TITLE_MAX_CHARS { .. }
if text.chars().any(char::is_control) { .. }   // \t, \n and other control characters
```

### Bytes vs characters

| Text | `.len()` (bytes) | `.chars().count()` |
|---|---|---|
| `hello` | 5 | 5 |
| `नमस्ते` | 18 | 6 |
| `🦀` | 4 | 1 |
| `"字".repeat(100)` | 300 | 100 |

A 100-byte limit would allow only about 33 Hindi letters. For a title, "100 characters" is the fair rule. The test `good_titles_parse` uses `"字".repeat(100)` to catch the `.len()` mistake.

`.trim()` is only used to **check** here. The stored title is still the original text. Changing the text (trimming, lowercasing) is a transformation: day 16.

### The second bug: `#[derive(Default)]`

I first wrote `#[derive(Default, Deserialize)]`. `Default` adds `SnippetTitle::default()`, which builds `SnippetTitle(String::new())`, a blank title, without going through `try_from`. That breaks the type's one promise.

Rule: a newtype that checks its value only gets derives that can't **create** a value. `Debug`, `Clone` and `PartialEq` only print, copy or compare a value that already exists, so they're safe. `Default` creates one without the check.

```
POST /snippets  {"title": "   ", ...}          -> 422  title: title must not be blank
POST /snippets  {"title": "Hello world", ...}  -> 201
```

## Tests

| Test | Checks |
|---|---|
| `good_email_parses` | `a@b.co` parses, `as_str` gives it back |
| `bad_emails_are_rejected` | `""`, `ab.co`, `@b.co`, `a@@b.co`, `a@b`, `a@.co`, `a@b.`, `a b@c.co` |
| `too_long_email_is_rejected` | 255 bytes |
| `good_titles_parse` | English, Hindi with an emoji, 100 Chinese characters (300 bytes) |
| `bad_titles_are_rejected` | empty, only spaces, a new line, a tab, 101 characters |
| `bad_email_is_422_with_the_reason` (in `auth/tests.rs`) | `/signup` with `no-at-sign` gives 422 and my message |

`cargo test`: **21 passed** (15 auth from day 14, 1 new auth, 5 fields). `cargo clippy --all-targets`: no warnings in the app code.

## Questions to test myself

1. What's the difference between syntactic and semantic validation? *Syntactic checks the shape and can be done from the text alone. Semantic checks the meaning and needs something else: today's date, another field, the database.*
2. Why isn't frontend validation enough? *Anyone can send a request with curl or Postman and skip the frontend completely.*
3. Why does `Email` have a private field? *So the only way to make one is `try_from`. If the field were `pub`, anyone could write `Email(String::from("junk"))`.*
4. Why is a bad email a 422 and not a 400? *The JSON itself was fine and was read. One value broke a rule. 400 is for JSON that can't be read at all.*
5. Why `.chars().count()` for titles but `.len()` for emails? *Titles can be in any language, and one character can be 1 to 4 bytes. `.len()` counts bytes. Emails are almost always plain English letters, and their limit is in bytes anyway.*
6. Why is `#[derive(Default)]` wrong on `SnippetTitle`? *It makes a blank title without going through the check.*

## Still open

- `Username` from the plan is skipped: `snipbox` has no usernames.
- The error answer is plain text, one error at a time. Day 16: a `ValidJson<T>` extractor and a JSON 422 with every field's error.
- No transformations yet: `A@X.com` and `a@x.com` are two different accounts. Day 16 trims and lowercases.
- `language` and `code` in snippets are still plain `String`s.
- Snippets still aren't protected by login (layers, days 17 and 18).
