# FP Day 11: authentication part 1, signup with argon2

Video 8, from 0:00 to 32:00: the history of auth, sessions vs tokens, stateful vs stateless. Build: `POST /api/v1/signup` in `snipbox`, with the password stored as an argon2 hash. The code is in `snipbox/src/auth.rs`, with two experiments in `snipbox/examples/hash1.rs` and `block1.rs`.

## From the video

| Idea | In one line |
|---|---|
| Authentication | Who are you? |
| Authorization | Are you allowed to do this? |
| HTTP is stateless | Every request stands alone, so the client must send "it's me again" with every request: a session id in a cookie, or a token in a header. |
| Session (stateful) | The server keeps the data (which user, when it expires) under a session id. The client keeps only the id, in a cookie. |
| Token, like a JWT (stateless) | The token carries the user's info and a signature made with the server's secret. The server checks the signature and remembers nothing. It is signed, not encrypted: anyone can read it, nobody can change it. |

## Hashing, not encryption

- **Encryption** can be undone with a key. If the key leaks, every password leaks.
- **A hash** is one-way. To check a login, hash the typed password again and compare the two hashes.

What argon2 stores, all in one string:

```
$argon2id $v=19 $m=19456,t=2,p=1 $cLQINHCqQW0DRrwo7rIo2w $FPua2zWud...T64zM
 algorithm version  settings          salt (16 random bytes) hash (32 bytes)
```

- `m=19456`: 19 MB of memory per hash. `t=2`: 2 passes. `p=1`: 1 thread.
- **The salt** is random for every hash, so the same password gives a different hash each time (`hash1.rs` showed it). Two users with `hunter42` don't look alike, and ready-made tables of hashed passwords are useless.
- The salt and settings are inside the string, so `verify_password` needs only that string. No salt column.

**Slow on purpose:** a fast hash like SHA-256 lets a thief with a graphics card try billions of guesses per second. argon2 costs 17 ms and 19 MB per guess. A user waits 17 ms once, and an attacker waits that long for every guess.

| Build | One hash |
|---|---|
| `cargo run` (debug, no optimizations) | about 333 ms |
| `cargo run --release` | about 17 ms |

## Why `spawn_blocking`

A task only gives its thread to another task at an `.await`. A hash has no `.await` inside, so it holds the thread until it is done.

`block1.rs` runs a ticker that prints every 100 ms, on a runtime with a single thread (`flavor = "current_thread"`):

| | What the ticks did |
|---|---|
| A: `slow_hash()` called directly | stopped: no tick between 221 ms and 575 ms |
| B: `tokio::task::spawn_blocking(\|\| slow_hash(...)).await` | kept coming every ~110 ms |

In a server, the ticker is everyone else's request. `spawn_blocking` sends the closure to a separate pool of threads made for blocking work, and returns a `JoinHandle<String>`. Awaiting it gives `Result<String, JoinError>`.

## The signup handler

| Request | Reply |
|---|---|
| new email, password 8 to 128 bytes | `201 Created` + `{"id":1,"email":"a@x.com"}` |
| password under 8 or over 128 bytes | `422`, in about 1 ms, before any hashing |
| email that already signed up | `409 Conflict` |
| missing field | `422` from axum |

The order inside `signup`:

1. **Check the length first.** It's cheap, so bad requests cost nothing (1 ms against 340 ms).
2. **Hash inside `spawn_blocking(move || ...)`.** `move` gives `password` to the closure, because the closure runs on another thread that may outlive the handler.
3. **Take the write lock after the hash.** A std `RwLock` guard can't be held across an `.await` (axum won't compile it), and holding the lock for 350 ms would block everyone.
4. **Check for a duplicate and insert under the same lock,** so two signups with the same email at the same moment can't both get in.

Three types for one account:

| Type | Has the hash? | Why |
|---|---|---|
| `NewAccount` (Deserialize) | no, the plain password | what comes in |
| `Account` (no Serialize) | yes | what is stored; it can't be sent by mistake |
| `AccountView` (Serialize) | no | what goes out |

## What I learned by running it

- **Signing up again with the same email replaced the first account.** `HashMap::insert` overwrites, so anyone could take over any account. That's called account takeover. Now it's `409`.
- A refused signup doesn't use up an id: the `return Err(...)` comes before `next_id += 1`, so the ids stay 1, 2, 3.
- `len()` counts bytes, not letters (`é` is 2 bytes). That's fine for a size limit.
- With no upper limit, someone could send a 10 MB password and make the server hash it over and over.
- `PasswordHasher` and `PasswordVerifier` are traits. Their methods only exist when they are imported.
- Clippy suggests `!(8..=128).contains(&length)` instead of `length < 8 || length > 128`: a range that knows whether it contains a number.

## Still open

- No login yet. `password_hash` is never read, hence the warning, until day 12.
- The email isn't checked: `abc` is accepted.
- `.unwrap()` on `spawn_blocking`: if hashing panicked, the request would fail with no proper `500`.
- Accounts live in RAM and disappear on restart.
- `409` tells anyone which emails have accounts (account enumeration). That's revisited on day 13.

## Post idea

"One signup froze my whole Rust server for 350 ms."
