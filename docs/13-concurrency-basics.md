# Concurrency Basics

## Threads Vs Async Tasks

Concurrency means multiple units of work make progress over time. In Rust services, that usually means a mix of:

- OS threads
- async tasks scheduled by a runtime

## `Send` And `Sync`

These marker traits matter in concurrent Rust:

- `Send`: a value can move safely between threads
- `Sync`: a value can be shared safely by reference across threads

You usually do not implement them yourself. The compiler derives them when your types are safe.

## Interior Mutability

Sometimes you need mutation through a shared owner. Common tools:

- atomics for small numeric state
- mutexes for protected structured state

## In This Gateway

- round-robin indexes use `AtomicUsize`
- rate-limit windows use `tokio::sync::Mutex<HashMap<...>>`
- cached entries are protected by a mutex

## Why Not Just Use Global Mutable Variables

Rust forbids easy unsynchronized mutation because that would create data races. The language pushes you toward explicit concurrency control.

## Project Connection

Read:

- [`src/load_balance.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/load_balance.rs)
- [`src/rate_limit.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/rate_limit.rs)
- [`src/cache.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/cache.rs)
