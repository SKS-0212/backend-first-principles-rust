# FP Day 16: validation, part 2 (transformations and error responses)

Video: [9. Validations and transformations for backend engineers](https://www.youtube.com/watch?v=qedj_JjjL-U), about 21:00 to the end.

Today `snipbox` learned two things:

1. It **cleans** input before checking it. `"  Asha@X.com "` and `asha@x.com` are now the same account.
2. It answers a bad signup with **every** field's error, as JSON, through a new `ValidJson<T>` extractor.

## Answers

1. **Transformation:** changing a value into the form the server wants, without changing what it means. Examples: trimming spaces, lowercasing an email, `"+91 98765-43210"` to `"+919876543210"`, the text `"42"` to the number `42`.
2. **Trim first, then validate.** Day 15's code validated first, so `" a@x.com "` hit the "no spaces" rule and got a 422 for a good email with one stray space.
3. **Lowercase the email on both signup and login.** If only signup does it, signup stores `a@x.com`, login looks up `A@X.com` as typed, and a real account gets a 401. The safest place is **inside the `Email` type**: everything that uses `Email` gets the cleaning, and nobody can forget.
4. **Never change a password, not even trim it.** A space at the end may really be part of it, and argon2 compares exact bytes. Lowercasing would also make `Hunter42` and `hunter42` the same password, which makes guessing easier.
5. **Two different cases.**
   - **Login (401):** say only "invalid credentials", never which part was wrong (day 13).
   - **Signup (422):** name each field. "email must contain @" reveals nothing secret, and the user needs to know what to fix.

## Transform, then validate

```rust
fn try_from(text: String) -> Result<Self, Self::Error> {
    let text: String = text.trim().to_lowercase(); // 1. transform
    // 2. the five rules from day 15 check the clean text
}
```

- `.trim()` returns a `&str`, a view without the spaces at both ends. It copies nothing. `.to_lowercase()` builds a new `String`.
- **Shadowing:** the new `let text` hides the parameter `text`, so the uncleaned text can't be used by mistake below that line.
- The "no spaces" rule still matters. `trim` only cuts the ends, so `a b@c.co` is still rejected.
- `"   "` becomes `""`, and rule 1 (`is_empty`) catches it.

### The login bug this exposed

Signup stored the clean email, but login still looked up the email exactly as typed. The test `email_case_and_spaces_do_not_make_a_new_account` failed first with `left: 401, right: 200`. Fix: `LoginRequest.email` is an `Email` too, so login cleans it the same way.

Side effect: a login with `no-at-sign` is now a 422, not a 401. That's fine, because it only says "this isn't an email", and nothing about whether an account exists.

## Every error at once

serde stops at the first bad field. To report all of them, reading and checking are now two steps.

```
body bytes --(Json, axum)--> SignupBody { email: String, password: String }   step 1: only broken JSON fails
           --(Validate)----> Signup     { email: Email,  password: Password }  step 2: every field is checked
```

### `?` stops early, a tuple `match` sees everything

```rust
impl Validate for Signup {
    type Raw = SignupBody;

    fn validate(raw: Self::Raw) -> Result<Self, FieldErrors> {
        let email: Result<Email, &'static str> = Email::try_from(raw.email);
        let password: Result<Password, &'static str> = Password::try_from(raw.password);

        match (email, password) {
            (Ok(email), Ok(password)) => Ok(Signup { email, password }),
            (email, password) => {
                let mut errors: FieldErrors = FieldErrors::default();
                if let Err(message) = email {
                    errors.add("email", message);
                }
                if let Err(message) = password {
                    errors.add("password", message);
                }
                Err(errors)
            }
        }
    }
}
```

Both checks run before anything is decided. The first arm matches only when **both** are OK. The second catches every other case and collects each error that's there. With `let email: Email = Email::try_from(raw.email)?;` the function would return at the first error, which is exactly the serde problem.

### `Password`

```rust
pub struct Password(String); // no #[derive(Debug)]
```

- The length rule (8 to 128 bytes) moved out of `signup` into `Password::try_from`.
- No trim and no lowercase. The test `signup_validate_cleans_the_email_but_not_the_password` checks that `" hunter42 "` keeps its spaces.
- No `Debug` on purpose: a careless `println!("{signup:?}")` or log line can't print a password.

### `FieldErrors` and `IntoResponse`

```rust
#[derive(Debug, Default)]
pub struct FieldErrors(BTreeMap<&'static str, &'static str>);

impl IntoResponse for FieldErrors {
    fn into_response(self) -> Response {
        let body: Value = json!({ "errors": self.0 });
        (StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response()
    }
}
```

- **`IntoResponse`** is the trait behind every handler return type. Any type of ours that implements it can be returned from a handler, or used as an extractor's rejection.
- **`BTreeMap`, not `HashMap`:** `HashMap` order is random and changed between two runs of `examples/btree1.rs`. `BTreeMap` keeps keys sorted, so the JSON is the same every time (`email` before `password`, whatever order they were added in).
- **`Default` is fine here**, unlike day 15's `SnippetTitle`. An empty `FieldErrors` breaks no rule. The question is always: can the default value be invalid?

**My bug:** I first wrote `json!({ "errors": format!("{:?}", self.0) })`. That made `errors` one long **string** with escaped quotes inside, JSON inside JSON:

```
{"errors":"{\"email\": \"email must ...\"}"}   <- mine
{"errors":{"email":"email must ..."}}          <- wanted
```

`json!` turns anything that implements `Serialize` into real JSON, and `BTreeMap` does. `{:?}` is for printing to people, never for building data.

### `ValidJson<T>`: one extractor for any `Validate` type

```rust
pub trait Validate: Sized {
    type Raw: DeserializeOwned;
    fn validate(raw: Self::Raw) -> Result<Self, FieldErrors>;
}

pub struct ValidJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidJson<T>
where
    S: Send + Sync,
    T: Validate,
{
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let raw: T::Raw = match Json::<T::Raw>::from_request(request, state).await {
            Ok(Json(raw)) => raw,
            Err(rejection) => return Err(body_error(rejection)),
        };
        match T::validate(raw) {
            Ok(value) => Ok(ValidJson(value)),
            Err(errors) => Err(errors.into_response()),
        }
    }
}
```

- **`FromRequest`, not `FromRequestParts`:** `AuthUser` only needs headers, but this needs the **body**. A body can be read only once, so a body extractor must be the last handler argument.
- It **reuses axum's `Json`** inside, like `examples/extract1.rs` reused `String`. All the JSON reading and content-type checks stay axum's; we only add step 2.
- `body_error` keeps axum's status (400 for broken JSON, 415 for a wrong content type) but answers in the same `{"errors": ...}` shape, so a client only has to read one shape.
- `impl<S, T>` means: for **any** state and **any** `T` that is `Validate`. Snippets can use it later without a new extractor.
- The handler now reads: `async fn signup(State(state): State<AuthState>, ValidJson(new): ValidJson<Signup>)`. No validation code in the handler at all.

**Second slip, again:** the IDE wrote `async fn from_request(...) -> impl Future<Output = ...> + Send`, the same mistake as day 13 (E0728). With `async fn`, the return type is just `Result<Self, Self::Rejection>`. Claude finished this task when I asked.

## Real requests

```
POST /signup  {"email":"no-at-sign","password":"short"}
-> 422 {"errors":{"email":"email must contain @","password":"password must be 8 to 128 bytes long"}}

POST /signup  {"email":"  Asha@X.com ","password":"hunter42"}
-> 201 {"id":1,"email":"asha@x.com","role":"admin"}

POST /signup  {"email":"asha@x.com", ...}  -> 409   (same account)
POST /login   {"email":"ASHA@x.com", ...}  -> 200   {"id":1,"email":"asha@x.com","token":"eyJ..."}

POST /signup  {"email":            (broken JSON)
-> 400 {"errors":{"body":"Failed to parse the request body as JSON: email: EOF while parsing a value at line 1 column 10"}}
```

## Tests

| Test | Checks |
|---|---|
| `email_is_trimmed_and_lowercased` | `"  A@X.Com "` becomes `a@x.com` |
| `email_case_and_spaces_do_not_make_a_new_account` | `Asha@X.com` 201, `asha@x.com` 409, login with `"  ASHA@x.COM "` 200 |
| `field_errors_become_a_422_json` | 422 and the exact JSON, sorted |
| `signup_validate_collects_every_error` | both errors from one call |
| `signup_validate_cleans_the_email_but_not_the_password` | email cleaned, password untouched |
| `signup_with_two_bad_fields_lists_both` | the same through HTTP |
| `broken_json_is_400_with_a_json_error` | 400 with `errors.body` |

Day 15's `bad_email_is_422_with_the_reason` still passes: it only checks that the body *contains* the message, and the JSON still does.

`cargo test`: **28 passed**. `cargo clippy --all-targets`: no warnings in the app code (only unused fields in the small examples).

## Questions to test myself

1. Why transform before validating? *So a value with harmless noise (a stray space, capital letters) is cleaned and accepted, instead of rejected.*
2. Why put the lowercasing inside `Email` and not in the signup handler? *Then signup and login, and anything later, clean it the same way automatically. Two separate handlers can drift apart; the login bug showed it.*
3. Why does `?` give only one error? *It returns from the function at the first `Err`, so later checks never run.*
4. Why `BTreeMap` for the errors? *Its keys are always sorted, so the JSON is the same on every run.*
5. Why `FromRequest` and not `FromRequestParts` for `ValidJson`? *It has to read the body, and only `FromRequest` gets the body.*
6. Why no `Debug` on `Password`? *So it can't be printed into logs by mistake.*

## Still open

- `NewSnippet` still uses `Json` and serde's `try_from`, so a snippet with two bad fields shows only the first error. Moving it to `ValidJson` is a small follow-up.
- `language` and `code` have no rules yet (allowed languages, a size limit for `code`).
- Error messages are fixed English text. Clients that want codes (`"too_short"`) would need a richer error type.
- Snippets still aren't protected by login: layers and shared state, days 17 and 18.
