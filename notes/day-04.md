# FP Day 4: methods, idempotency and CORS

Video: 5. Understanding HTTP for backend engineers, [16:23 to 38:51](https://www.youtube.com/watch?v=a3C1DMswClQ&t=983s) (methods, idempotency, OPTIONS and CORS)

## What each method is for

| Method | Used to | Idempotent? |
|---|---|---|
| `GET` | read data | yes |
| `POST` | create new data | no |
| `PUT` | replace the whole thing | yes |
| `PATCH` | change only some fields | not guaranteed |
| `DELETE` | remove data | yes |

## Idempotent

Sending the same request many times leaves the **server** in the same state as sending it once.

It is about the state of the server, not about the response. The first `DELETE /users/42` may answer `200` and the second `404`, but user 42 is gone either way, so `DELETE` is idempotent.

Why it matters: networks fail. If the reply gets lost, the client doesn't know whether the request worked. An idempotent request is safe to send again. Repeating a `POST /orders` could create two orders.

`PATCH` depends on the change: "set age to 25" is safe to repeat, "add 1 to age" is not.

## CORS and the OPTIONS request

An origin is scheme + host + port. `http://localhost:3000` and `http://localhost:7878` are different origins.

When a page calls a different origin, the browser adds an `Origin` header and checks whether the server allows it.

For some requests the browser first sends an `OPTIONS` request, called a **preflight**. It asks: is this origin, method and set of headers allowed? The real request goes out only if the answer is yes.

| The browser asks with | The server answers with |
|---|---|
| `Origin` | `Access-Control-Allow-Origin` |
| `Access-Control-Request-Method` | `Access-Control-Allow-Methods` |
| `Access-Control-Request-Headers` | `Access-Control-Allow-Headers` |

Not every cross-origin request gets a preflight. These do:

- methods such as `PUT`, `PATCH` and `DELETE`
- extra headers such as `Authorization`
- a JSON body (`Content-Type: application/json`)

A plain cross-origin `GET` goes straight to the server. If the server doesn't allow the origin, the browser hides the response from the page.

The **browser** enforces CORS, not the server. The server only states its policy in headers. curl ignores CORS completely, so CORS doesn't replace authentication.

## What I built

- `examples/step6.rs`: puts header lines into a `HashMap`.
- `src/request.rs`: `parse_headers` turns the header lines into a map with lowercase names. `is_complete` says whether the whole request has arrived. 14 tests in total.
- `src/main.rs`: reads in a loop until the request is complete, prints the size of the body, answers `OPTIONS`, and sends the CORS headers with every reply.

## What I learned by running it

- A `HashMap` keeps one value per key. Inserting `content-type` twice replaced the first value.
- Header names ignore case, so store them in lowercase and look them up in lowercase.
- **One `read` is not one request.** With a 10,000-byte body, a single read into a 4096-byte buffer got only 3,940 bytes of the body, and the server still answered `200 OK`.
- The fix is a loop: read, add the bytes to a `Vec`, and stop when the body has `Content-Length` bytes. The same request then took three reads: 4096 + 4096 + 1964 = 10,156 bytes.
- Compare with `>=`, not `==`. With `==`, a client that sends extra bytes would make the server wait for nothing.
- Broken headers must also stop the loop. More bytes won't repair them, so the server answers `400`.
- `http://127.0.0.1:7878` and `http://localhost:7878` reach the same server but are different origins, so one server is enough to test CORS.
- Without the CORS headers, the browser sent `OPTIONS` and never sent the `PUT`. With them, it sent `OPTIONS` and then `PUT`.
- The real reply needs `Access-Control-Allow-Origin` too, not only the preflight reply.

## Still open

- The server accepts a body of any size. It needs a limit.
- A client that promises 5 bytes and never sends them keeps the server waiting. It needs a timeout.
- A `Content-Length` that isn't a number counts as 0. It should get a `400`.

## Post idea

"My server replied 200 OK while losing 60% of the data."
