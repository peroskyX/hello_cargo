# Async Rust And Tokio

## Why Async Exists

API gateways spend a lot of time waiting:

- waiting for incoming sockets
- waiting for upstream responses
- waiting for timers

Async Rust lets one thread handle many waiting operations efficiently.

## Core Keywords

- `async fn`
- `await`
- `Future`

```rust
async fn fetch() -> String {
    "done".to_string()
}
```

Calling `fetch()` creates a future. `.await` drives it to completion.

## Tokio

Tokio is the async runtime used here. It provides:

- task scheduling
- async networking
- timers
- synchronization primitives

## Example

```rust
#[tokio::main]
async fn main() {
    tokio::spawn(async {
        println!("running in a task");
    });
}
```

## In This Gateway

- the server runs on Tokio
- upstream proxy calls are async
- tests use `#[tokio::test]`
- cache and limiter locks use async-aware synchronization

## Common Mistakes

- blocking inside async handlers
- holding a lock across long awaits
- assuming async automatically means faster

## Project Connection

Read:

- [`src/main.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/main.rs)
- [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs)
- [`tests/gateway.rs`](/Users/peter/Desktop/Rust/hello_cargo/tests/gateway.rs)
