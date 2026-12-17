# FP Day 5: status codes, caching, compression and keep-alive

Video: 5. Understanding HTTP for backend engineers, [38:51 to the end](https://www.youtube.com/watch?v=a3C1DMswClQ&t=2331s)

## Status codes

The first digit says who has to act next.

| Group | Meaning | Examples |
|---|---|---|
| `2xx` | success | `200 OK`, `201 Created`, `204 No Content` |
| `3xx` | redirection: look somewhere else | `301 Moved Permanently`, `304 Not Modified` (use your own copy) |
| `4xx` | the client made a mistake | `400 Bad Request`, `404 Not Found` |
| `5xx` | the server failed | `500 Internal Server Error` |

### 401 and 403

- `401 Unauthorized`: the server doesn't know **who you are**. The credentials are missing or wrong. Logging in may fix it.
- `403 Forbidden`: the server knows who you are, but you **aren't allowed** to do this. Logging in again won't help.

The name of 401 is misleading: it is about authentication (who you are), not authorization (what you may do).

## Caching with ETag

An `ETag` is a short fingerprint of the content. When the content changes, the fingerprint changes.

1. First request: the server sends the body and `ETag: "abc"`. The browser keeps both.
2. Next request: the browser sends `If-None-Match: "abc"`.
3. Same fingerprint: the server sends `304 Not Modified` with **no body**, and the browser uses its copy.
4. Different fingerprint: the server sends `200 OK` with the new body and a new `ETag`.

The request still happens. What is saved is the download of the body.

## Keep-alive

Opening a TCP connection takes a round trip before any data can be sent, and HTTPS adds more. Keep-alive uses the same connection for many requests, **one after another**, so that cost is paid once.

In HTTP/1.1 this is the default. A server that wants to close sends `Connection: close`, which mine does after every response.

## Compression

The server makes the body smaller before sending it, and the client unpacks it. They agree through headers: the client sends `Accept-Encoding: gzip`, and the server answers with `Content-Encoding: gzip`.

This is one case of content negotiation: the client says what it accepts (`Accept`, `Accept-Language`, `Accept-Encoding`) and the server picks.

## HTTPS

HTTPS is the same HTTP, sent through an encrypted TLS connection. It gives three things:

- nobody on the way can read it
- nobody on the way can change it unnoticed
- the certificate proves which server you are talking to

## What I built

- `src/status.rs`: a `StatusCode` enum with `code()` and `reason()`, instead of strings like `"200 OK"`.
- `src/etag.rs`: `make_etag` hashes the body and returns the hash in double quotes.
- `src/compress.rs`: `gzip` packs text with the `flate2` crate, the project's first dependency.
- `src/main.rs`: `handle_client` runs in its own thread and answers many requests on one connection, with a 5-second limit for silent clients. It answers `304` when the client's copy is still good, and packs replies over 1000 bytes when the client accepts gzip.
- 22 tests in total.

## The same page, three ways

The test page `/big` is the word `hello` repeated 20,000 times.

| Request | Status | Body sent |
|---|---|---|
| plain | `200` | 120,000 bytes |
| with `Accept-Encoding: gzip` | `200` | 218 bytes |
| with the saved ETag in `If-None-Match` | `304` | 0 bytes |

Repeated text is the best case for gzip. Real pages shrink much less.

## What I learned by running it

- **A bug can hide behind a correct page.** I stored header names in lowercase but looked up `"Accept-Encoding"` with capitals. The compiler, clippy and 22 tests were all happy, and the page was right, but gzip never ran. Only measuring the size showed it.
- An unexpected compiler warning is often a real bug. `method reason is never used` meant I wasn't sending the reason text.
- An ETag saves the download, not the work. The server still builds and hashes the page to compare it.
- A `304` has no body, and it shouldn't say `Content-Length: 0`, because the real page isn't empty.
- gzip makes very short text **bigger**, because it adds its own header.
- Packed data isn't text, so the response has to be sent as bytes.
- Keep-alive made the one-client-at-a-time problem worse: one silent client blocked everyone. A thread per client fixes the blocking, and the timeout frees the threads of silent clients.
- Check that a test can fail. My first thread test passed only because the silent client had already timed out.

## Still open

- A body of any size is accepted. It needs a limit.
- A `Content-Length` that isn't a number counts as 0. It should get a `400`.
- One thread per client is simple but costs memory with thousands of clients. Async (tokio) solves this later.
- The packed and plain versions share one ETag. Strictly, they should have different ones.

## Post idea

"Two capital letters made my server send 550x more data. All 22 tests passed."
