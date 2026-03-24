# Closures And Functional Patterns

## Closures

Closures are anonymous functions that can capture values from the surrounding scope.

```rust
let add_one = |value: i32| value + 1;
```

## Common Uses

- iterator adapters like `map`, `filter`, `fold`
- lazy setup helpers like `or_insert_with`
- short transformation logic

## Example

```rust
let count = values.iter().filter(|value| **value > 10).count();
```

## Useful Pattern In This Gateway

```rust
let entry = windows.entry(key).or_insert_with(|| WindowState {
    started_at: now,
    count: 0,
});
```

That closure runs only if the key is absent.

## Why This Matters

Closures let you express transformations clearly without creating tiny named functions everywhere.

## Common Mistakes

- trying to force everything into iterator chains
- capturing more data than needed
- making code less readable in the name of being clever

## Project Connection

Read:

- [`src/config.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/config.rs)
- [`src/rate_limit.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/rate_limit.rs)
