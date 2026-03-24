# Rust Learning Path For The API Gateway

This directory is a concept-first Rust course built around the gateway in this repository. Read it in order if you are new to Rust. Jump around if you already know the basics and want to study only the backend and async pieces.

## Recommended Reading Order

1. [01-toolchain-and-cargo.md](/Users/peter/Desktop/Rust/hello_cargo/docs/01-toolchain-and-cargo.md)
2. [02-variables-types-and-mutability.md](/Users/peter/Desktop/Rust/hello_cargo/docs/02-variables-types-and-mutability.md)
3. [03-functions-expressions-and-control-flow.md](/Users/peter/Desktop/Rust/hello_cargo/docs/03-functions-expressions-and-control-flow.md)
4. [04-ownership-borrowing-and-slices.md](/Users/peter/Desktop/Rust/hello_cargo/docs/04-ownership-borrowing-and-slices.md)
5. [05-lifetimes.md](/Users/peter/Desktop/Rust/hello_cargo/docs/05-lifetimes.md)
6. [06-structs-enums-and-pattern-matching.md](/Users/peter/Desktop/Rust/hello_cargo/docs/06-structs-enums-and-pattern-matching.md)
7. [07-modules-crates-and-visibility.md](/Users/peter/Desktop/Rust/hello_cargo/docs/07-modules-crates-and-visibility.md)
8. [08-collections-strings-and-iterators.md](/Users/peter/Desktop/Rust/hello_cargo/docs/08-collections-strings-and-iterators.md)
9. [09-error-handling.md](/Users/peter/Desktop/Rust/hello_cargo/docs/09-error-handling.md)
10. [10-traits-generics-and-derives.md](/Users/peter/Desktop/Rust/hello_cargo/docs/10-traits-generics-and-derives.md)
11. [11-closures-and-functional-patterns.md](/Users/peter/Desktop/Rust/hello_cargo/docs/11-closures-and-functional-patterns.md)
12. [12-smart-pointers-and-shared-state.md](/Users/peter/Desktop/Rust/hello_cargo/docs/12-smart-pointers-and-shared-state.md)
13. [13-concurrency-basics.md](/Users/peter/Desktop/Rust/hello_cargo/docs/13-concurrency-basics.md)
14. [14-async-rust-and-tokio.md](/Users/peter/Desktop/Rust/hello_cargo/docs/14-async-rust-and-tokio.md)
15. [15-http-server-and-client-concepts.md](/Users/peter/Desktop/Rust/hello_cargo/docs/15-http-server-and-client-concepts.md)
16. [16-middleware-and-request-pipelines.md](/Users/peter/Desktop/Rust/hello_cargo/docs/16-middleware-and-request-pipelines.md)
17. [17-serialization-and-config.md](/Users/peter/Desktop/Rust/hello_cargo/docs/17-serialization-and-config.md)
18. [18-jwt-authentication.md](/Users/peter/Desktop/Rust/hello_cargo/docs/18-jwt-authentication.md)
19. [19-rate-limiting.md](/Users/peter/Desktop/Rust/hello_cargo/docs/19-rate-limiting.md)
20. [20-load-balancing.md](/Users/peter/Desktop/Rust/hello_cargo/docs/20-load-balancing.md)
21. [21-caching.md](/Users/peter/Desktop/Rust/hello_cargo/docs/21-caching.md)
22. [22-testing-rust-services.md](/Users/peter/Desktop/Rust/hello_cargo/docs/22-testing-rust-services.md)
23. [23-performance-basics.md](/Users/peter/Desktop/Rust/hello_cargo/docs/23-performance-basics.md)
24. [24-observability.md](/Users/peter/Desktop/Rust/hello_cargo/docs/24-observability.md)

## How The Docs Map To The Gateway

- Fundamentals: `01` through `11`
- Shared state, concurrency, and async: `12` through `14`
- Gateway architecture: `15` through `21`
- Quality and operations: `22` through `24`

## Code Anchors

Use these files alongside the docs:

- [`src/config.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/config.rs)
- [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs)
- [`src/proxy.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/proxy.rs)
- [`src/auth.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/auth.rs)
- [`src/rate_limit.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/rate_limit.rs)
- [`src/load_balance.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/load_balance.rs)
- [`src/cache.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/cache.rs)

## How To Study

- Read a topic.
- Open the linked source file.
- Run `cargo test` after each major code change.
- Trace one request through the pipeline in [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs).
- Re-implement a small section yourself before moving to the next topic.
