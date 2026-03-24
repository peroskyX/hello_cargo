# Load Balancing

## Why Load Balancing Exists

A gateway often fronts multiple instances of the same service. Load balancing decides which backend receives the next request.

## Common Strategies

- round robin
- weighted round robin
- least connections
- hashing by client or key

## Chosen Strategy

This project uses round robin.

Why:

- simple
- deterministic
- teaches shared state and atomics

## Mental Model

Store an index per upstream pool. Each request increments the counter and picks:

```text
backends[index % backends.len()]
```

## In This Gateway

[`src/load_balance.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/load_balance.rs) uses `AtomicUsize` counters so concurrent requests can safely rotate through backends.

## Common Mistakes

- forgetting empty pool validation
- using a mutex for a simple counter when an atomic would do
- assuming round robin automatically means health-aware routing
