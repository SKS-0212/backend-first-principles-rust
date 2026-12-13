# FP Day 1: the roadmap

Video: [1. Roadmap for backend from first principles](https://www.youtube.com/watch?v=0Rwb4Xmlcwc&list=PLui3EUkuMTPgZcV0QhQrOcwMPcBCcd_Q1) (31 min)

## The big idea

Don't think about a backend problem in terms of one framework ("how do I do this in Express / Django / axum?").
First understand the logic underneath: what has to happen and why. A framework is just one way of writing that logic down.

If I know the logic, I can pick up any framework or language. If I only know the framework, I'm stuck when it changes.

## The map (what the series covers)

1. **The request:** HTTP, routing, serialization
2. **Who are you, and is this valid?:** authentication and authorization, validation, controllers, services, repositories, middleware, request context
3. **API design:** REST
4. **Data:** databases (Postgres), caching, task queues and background jobs, full-text search
5. **Production-grade:** error handling and fault tolerance, configuration, logging/monitoring/observability, graceful shutdown, security
6. **Scale:** scaling and performance, concurrency and parallelism (IO-bound vs CPU-bound)
7. **More capabilities:** object storage, real-time backends
8. **Quality and shipping:** testing, the Twelve-Factor App, OpenAPI, webhooks, DevOps

## How I'm doing it

- Watch each topic, then build it myself in Rust.
- Start below the framework: on FP day 2 I write a server on a raw TCP socket, and only switch to axum on FP day 8, once I know what it hides.
- One post on X every day.

## Post idea

"Frameworks change every few years. HTTP, databases and queues don't. I'm learning the part that doesn't change."
