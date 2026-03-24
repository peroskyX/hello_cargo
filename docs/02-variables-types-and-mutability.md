# Variables, Types, And Mutability

## What This Topic Covers

Rust variables are immutable by default. You opt into mutation with `mut`. That default helps the compiler reason about your program and helps you reason about state.

## Mental Model

- immutable by default
- explicit mutation
- strong static typing
- shadowing lets you reuse names without mutating old values

## Syntax

```rust
let port = 3000;
let mut request_count = 0;
request_count += 1;

let request_count = request_count.to_string();
```

The last line is shadowing, not mutation.

## Common Types

- integers like `u64`, `usize`, `i32`
- booleans with `bool`
- text with `String` and `&str`
- tuples and arrays for small fixed groups

## Why Rust Cares

Precise types prevent a lot of bugs in networking code. In this gateway:

- status codes use a dedicated type
- cache TTLs become `Duration`
- rate-limit counts are integers
- config structs use typed fields instead of stringly-typed maps

## Code Sample

```rust
use std::time::Duration;

let max_requests: u64 = 60;
let timeout = Duration::from_millis(5_000);
```

## Common Mistakes

- using `String` when `&str` would do
- overusing `mut`
- choosing signed integers where only non-negative values make sense

## In This Gateway

Look at:

- [`src/config.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/config.rs)
- [`src/rate_limit.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/rate_limit.rs)

Notice how counts, timeouts, and booleans are all modeled with exact types.
