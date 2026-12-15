# FP Day 3: what an HTTP request really is

Video: 5. Understanding HTTP for backend engineers, [0:00 to 16:23](https://www.youtube.com/watch?v=a3C1DMswClQ) (intro, evolution, messages, headers)

## HTTP is stateless

The server doesn't remember past interactions. Every request is treated as a brand new one, so each request must carry everything the server needs to understand it.

Then how does a user stay logged in? The client sends proof of who they are with **every** request, usually in a cookie. After login that proof is a session id or a token, not the password itself.

## The shape of a message

| Part | Request | Response |
|---|---|---|
| First line | method, path, version: `GET /hello HTTP/1.1` | version, status: `HTTP/1.1 200 OK` |
| Headers | `Host: example.com`, ... | `Content-Type: text/plain`, ... |
| Blank line | yes | yes |
| Body | optional | optional |

The only structural difference is the first line. A request says what it wants. A response says how it went.

`Host` is just a header, not a separate part.

## Why headers exist

Headers are metadata about the message, like the address on a parcel: you can handle the parcel without opening it. If that information were mixed into the URL or the body, every server and proxy on the way would have to dig through the content to find it.

## What I built

- `examples/step4.rs`: prints a real HTTP request line by line and answers in HTTP.
- `examples/step5.rs`: splits a line of text into a struct, using `?` on `Option`.
- `examples/echo.rs`: the Day 2 echo server, moved out of `main.rs`.
- `src/request.rs`: `parse_request_line` turns `GET /hello HTTP/1.1` into a `RequestLine` with method, path and version. 5 tests.
- `src/main.rs`: a server that replies `200 OK` when the request line parses and `400 Bad Request` when it doesn't.

## What I learned by running it

- An HTTP/1.1 request is plain text. curl's whole request was 95 bytes. (HTTP/2 and HTTP/3 send the same information in a binary format.)
- Every line ends with `\r\n`. A line with only `\r\n` marks the end of the headers.
- Opening a page once in the browser sent two requests: the page, and `/favicon.ico` for the tab icon.
- `Content-Length` tells the client how many bytes the body has.
- A buffer holds at most its own size per `read`. A request that doesn't fit needs more reads.
- `?` on an `Option` returns `None` from the function early. `unwrap` would let one bad request crash the server.
- My version check used `contains("HTTP/")`, which accepted `xHTTP/1.1`, and the tests didn't notice. Fixed with `starts_with` and a stronger test.

## Post idea

"An HTTP request is just text. I read one off a raw socket and parsed it by hand."
