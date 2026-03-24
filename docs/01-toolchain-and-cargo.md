# Toolchain And Cargo

## What This Topic Covers

Rust development starts with the toolchain: `rustc`, `cargo`, `rustup`, the standard library, and the crate ecosystem. Cargo is not just a package manager. It builds code, runs tests, manages dependencies, and gives your project its shape.

## Why It Matters

Rust is strict. That strictness becomes productive only when you lean on Cargo constantly. In this gateway project, Cargo manages the async runtime, HTTP stack, JWT crate, config parser, and test dependencies.

## Core Commands

```bash
cargo new hello_cargo
cargo run
cargo check
cargo test
cargo fmt
```

`cargo check` is especially useful because it validates types and borrow rules without building a final binary.

## Mental Model

- `rustup`: installs and switches Rust toolchains
- `cargo`: project manager and build tool
- `Cargo.toml`: manifest
- `src/main.rs`: binary entrypoint
- `src/lib.rs`: shared library code

## In This Gateway

The manifest in [`Cargo.toml`](/Users/peter/Desktop/Rust/hello_cargo/Cargo.toml) declares:

- `tokio` for async execution
- `axum` for the HTTP server
- `reqwest` for upstream proxy requests
- `serde` and `toml` for config parsing
- `jsonwebtoken` for JWT validation

## Sample

```rust
fn main() {
    println!("Hello from Rust");
}
```

Turn that into an async server entrypoint:

```rust
#[tokio::main]
async fn main() {
    println!("Runtime ready");
}
```

## Common Mistakes

- Editing code without running `cargo check`
- Adding crates without understanding why they are needed
- Mixing everything into `main.rs` instead of splitting into modules

## Project Connection

Study:

- [`src/main.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/main.rs)
- [`src/lib.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/lib.rs)

These show the common Rust pattern of a thin binary entrypoint and a reusable library crate.
