# Modules, Crates, And Visibility

## Crates

A crate is a compilation unit. This project contains:

- a library crate in [`src/lib.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/lib.rs)
- a binary crate entrypoint in [`src/main.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/main.rs)

## Modules

Modules split the crate into manageable parts:

- `auth`
- `cache`
- `config`
- `error`
- `load_balance`
- `proxy`
- `rate_limit`
- `server`

## Visibility

- private by default
- `pub` exposes items outside the module

This default prevents accidental API sprawl.

## Example

```rust
mod config;

pub fn run() {}
```

## Why It Matters

A backend service becomes unreadable fast if every type is public and every function lives in one file. Rust’s module system helps you keep boundaries honest.

## In This Gateway

The library exports only the pieces the binary or tests need. Internal helper functions remain private, especially in the request pipeline.

## Project Connection

Open [`src/lib.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/lib.rs) first, then jump into each module from there.
