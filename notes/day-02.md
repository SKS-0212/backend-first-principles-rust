# FP Day 2: what a backend is

Videos: 2. Walk the path of a true backend engineer · 3. What is a Backend, how do they work and why do we need them? · 4. Benefits of learning backend engineering from first principles (33 min total)

## The big idea

A backend is a computer running a program that listens on an open port, reachable over the internet, so clients can connect to it.

That's it. Everything else (frameworks, databases, queues) is built on top of "a program listening on a port".

## The path of a request

From typing a URL in the browser to my code receiving it:

```
Browser → DNS → AWS → firewall → AWS instance → Nginx → my app on localhost:8080
```

| Step | What it does |
|---|---|
| DNS | Turns the domain name into an IP address |
| AWS (cloud) | Routes the traffic to the right machine |
| Firewall | Lets through only the ports that are allowed (for example 80 and 443) |
| Instance | The actual computer the backend runs on |
| Nginx | A reverse proxy: receives the public request and forwards it to my app |
| `localhost:8080` | My program, listening on a port that only the machine itself can reach |

## Why the frontend can't do the backend's job

1. **Security policies.** The browser sandbox is strict. A backend needs things a browser won't allow, such as writing to the file system for logs and monitoring.
2. **CORS.** The browser won't let frontend code read responses from another domain unless that server sends the right CORS headers. A server calling an external API has no such restriction.
3. **Databases.** A server holds persistent connections to the database. A browser can't. (Also: any database password shipped to the browser can be read by anyone who opens dev tools.)
4. **Computing power.** Users' machines vary a lot. Heavy work done in the browser is fast on one machine and slow on another, which hurts the user experience. On the server, I control the hardware.

## What I built: `http-from-scratch`

- `examples/step1.rs`: bind a port, accept clients, send "hello", close.
- `examples/step2.rs`: `accept()` waits until a client connects (made visible with a visitor counter).
- `examples/step3.rs`: `read()` waits until bytes arrive and returns how many came. `hi` + Enter is 3 bytes, `"hi\n"`.
- `examples/client.rs`: a test client (`TcpStream::connect`), because curl's telnet mode on Windows hides replies when you type.
- `src/main.rs`: an echo server that keeps reading and sends every chunk back.

## What I learned by running it

- `for stream in listener.incoming()` never ends: every turn waits inside `accept()` for the next client.
- A connection is identified by client IP + client port + server IP + server port. The OS gives each client a fresh temporary port.
- `read` returning `Ok(0)` means the client closed politely. Killing the client (Ctrl+C) sends a **reset** instead, which `read` reports as `Err` (os error 10054).
- A successful `write` only means my OS took the bytes. If the other side is gone, the error shows up on the *next* operation.
- Never `unwrap` a read or write on a client's connection: one client leaving would crash the server for everyone.
- **My server serves one client at a time.** While A is connected, the server is stuck in A's `read` loop and never returns to `accept()`. The OS still completes B's connection and queues B's bytes. As soon as A leaves, the server accepts B and B gets its reply.

## Post idea

"A backend is just a program listening on a port. Here it is in 15 lines of Rust." (with today's server and a screenshot of it running)
