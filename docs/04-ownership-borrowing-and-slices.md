# Ownership, Borrowing, And Slices

## The Big Idea

Ownership is Rust’s core safety model. Every value has one owner. Values can be moved, borrowed immutably, or borrowed mutably. The compiler enforces the rules so you do not get use-after-free or data races.

## Rules

1. Each value has one owner.
2. There can be many immutable borrows or one mutable borrow.
3. References must never outlive the value they point to.

## Simple Example

```rust
let s = String::from("gateway");
let len = s.len();
println!("{s} has length {len}");
```

`len()` borrows `s`; it does not take ownership.

## Move Example

```rust
let s = String::from("gateway");
let t = s;
```

After this, `s` cannot be used. Ownership moved into `t`.

## References

```rust
fn print_length(value: &String) {
    println!("{}", value.len());
}
```

More idiomatic:

```rust
fn print_length(value: &str) {
    println!("{}", value.len());
}
```

## Slices

Slices borrow part or all of a collection without owning it.

```rust
let path = "/api/private/users";
let prefix = &path[..12];
```

## Why It Matters Here

This gateway constantly borrows:

- request headers
- route references from config
- backend lists from pools
- shared app state behind `Arc`

If you understand ownership, the rest of Rust becomes much easier.

## Project Connection

Read:

- [`src/config.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/config.rs)
- [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs)
- [`src/proxy.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/proxy.rs)
