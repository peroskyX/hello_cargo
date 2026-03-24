# Collections, Strings, And Iterators

## Core Collections

- `Vec<T>` for ordered lists
- `HashMap<K, V>` for key-value lookup
- `VecDeque<T>` for queue-like access
- `String` for owned UTF-8 text
- `&str` for borrowed string slices

## Why They Matter Here

The gateway uses:

- `HashMap` for upstream pools and cache entries
- `Vec` for backend lists and routes
- `VecDeque` for cache eviction order
- `String` for route prefixes, pool names, and config values

## Iterators

Rust prefers iterator pipelines over index-heavy loops.

```rust
let even_numbers: Vec<_> = (1..=6).filter(|n| n % 2 == 0).collect();
```

## Example In Config Matching

```rust
let best = routes
    .iter()
    .filter(|route| path.starts_with(&route.path_prefix))
    .max_by_key(|route| route.path_prefix.len());
```

That pattern appears in route selection because the gateway chooses the longest matching prefix.

## Common Mistakes

- cloning strings too aggressively
- indexing when iteration would be simpler
- forgetting that `String` is UTF-8, not raw bytes

## Project Connection

Read:

- [`src/config.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/config.rs)
- [`src/cache.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/cache.rs)
- [`src/load_balance.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/load_balance.rs)
