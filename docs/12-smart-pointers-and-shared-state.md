# Smart Pointers And Shared State

## What Smart Pointers Are

Smart pointers are types that manage ownership in special ways. The two most important ones in this project are:

- `Box<T>` for heap allocation
- `Arc<T>` for shared ownership across tasks or threads

## Why `Arc` Matters Here

The HTTP server needs to share app state across many concurrent requests. A single owner is not enough. `Arc<T>` gives multiple owners while preserving memory safety.

```rust
use std::sync::Arc;

let state = Arc::new(AppState::new());
let cloned = Arc::clone(&state);
```

Cloning an `Arc` does not clone the whole inner value. It increments a reference count.

## Mutation And Shared State

Shared ownership does not automatically allow mutation. If you need mutation, pair `Arc` with a lock or atomics.

- `Arc<Mutex<T>>`
- `Arc<RwLock<T>>`
- `Arc<AtomicUsize>`

## In This Gateway

- the whole app state is wrapped in `Arc`
- the cache uses a mutex-protected map
- the load balancer uses atomics for round-robin counters

## Common Mistakes

- reaching for `Arc<Mutex<_>>` before checking if immutable data is enough
- locking large sections of logic
- cloning big inner values instead of cloning the smart pointer

## Project Connection

Read:

- [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs)
- [`src/cache.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/cache.rs)
- [`src/load_balance.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/load_balance.rs)
