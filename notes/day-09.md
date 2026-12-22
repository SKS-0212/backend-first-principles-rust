# FP Day 9: serialization

Video: [7. Serialization and Deserialization for backend engineers](https://www.youtube.com/watch?v=vzg90tY3uM0)

## Why it exists

A Rust struct and a JavaScript object are stored differently in memory, and the network only carries bytes. So both sides need one format they agree on.

- **Serialize:** turn my data into that format.
- **Deserialize:** turn the format back into my data.

A `POST` does this four times:

1. The client serializes its data and sends it.
2. The server deserializes it into a struct.
3. The server serializes the reply.
4. The client deserializes the reply.

| | Text (JSON, XML) | Binary (Protobuf, postcard) |
|---|---|---|
| Can I read it? | yes | no |
| Size | bigger | smaller |
| Field names inside | JSON repeats them every time | not sent |

JSON rules: keys are always strings in double quotes. A value can be a string, a number, `true`/`false`, `null`, a list or another object. JSON can also start with `[`.

## serde

`serde` does the converting, and a second crate knows the format: `serde_json` for JSON, `postcard` for binary. The struct stays the same.

```rust
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct User {
    id: u64,
    full_name: String,
    bio: Option<String>,
}
```

| JSON | Result |
|---|---|
| `"id": "42"` | error: a string, but `u64` expected |
| `"full_name"` instead of `"fullName"` | error: missing field `fullName` |
| no `bio` | fine, `None`, because it is an `Option` |

## JSON in axum

`Json` works in both directions. In the return type it serializes, in the parameters it deserializes.

```rust
async fn create_user(Json(new_user): Json<NewUser>) -> (StatusCode, Json<User>)
```

`NewUser` has no `id`, because the server chooses it, not the client.

axum checks the body before my handler runs, in this order:

| Status | Meaning |
|---|---|
| `415 Unsupported Media Type` | the `Content-Type` isn't JSON |
| `400 Bad Request` | it isn't valid JSON |
| `422 Unprocessable Entity` | valid JSON, but it doesn't fit the struct |

## The query as a struct

```rust
#[derive(Deserialize)]
struct UserQuery {
    page: Option<u64>,
}
```

On day 8 I wrote `query.get("query")` instead of `"page"`, and it compiled. With a struct, a wrong name in my code is a compile error. `?page=banana` gets a `400`.

## JSON or binary?

One user, `examples/size.rs`: 40 bytes as JSON, 9 as binary.

```
[42, 6, 83, 97, 99, 104, 105, 110, 0]
```

| Bytes | Meaning |
|---|---|
| `42` | the id |
| `6` | the name has 6 letters |
| `83 97 99 104 105 110` | S a c h i n |
| `0` | no bio |

There are no field names, so nobody can read it without the struct.

100 users, `examples/gzip_size.rs`:

| | JSON | Binary |
|---|---|---|
| plain | 4,741 bytes | 1,441 bytes |
| with gzip | 481 bytes | 565 bytes |

JSON repeats the field names 100 times, and gzip is good at removing repeats. JSON being the smaller one here depends on the data: the ids go up by 1. With random ids, binary was 9 to 13% smaller after gzip. Either way, most of the gap is gone.

Binary also breaks more easily. After adding one `Option` field in the middle of the struct, the old JSON could still be read, but the old postcard bytes gave an error. Protobuf handles this better, because it numbers its fields.

So: JSON for a public API and browsers. Binary between my own services, or for very many small messages.

## What I learned by running it

- serde reports the first problem only. My test JSON had two mistakes, and the missing `}` hid the wrong key.
- serde ignores names it doesn't know. `?pge=2` gives no error, just the default page.
- `curl -d` doesn't say the body is JSON, so axum answers `415`. `--json` sets the header.

## Still open

- The error replies are still plain text, not JSON.
- `create_user` gives every user the id 1. Real storage comes tomorrow.
- serde's `skip` and tagged enums.

## Post idea

"100 users: JSON is 3 times bigger than binary. Then I turned on gzip."
