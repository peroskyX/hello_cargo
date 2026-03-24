# Error Handling

## Rust’s Approach

Rust does not use exceptions for ordinary failure. Instead, functions return `Result<T, E>`.

```rust
fn parse_port(input: &str) -> Result<u16, std::num::ParseIntError> {
    input.parse()
}
```

## The `?` Operator

`?` propagates errors upward.

```rust
fn read_config() -> Result<String, std::io::Error> {
    let contents = std::fs::read_to_string("config.toml")?;
    Ok(contents)
}
```

## Custom Error Types

Real applications usually define a domain-specific error enum.

This project does that in [`src/error.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/error.rs).

Benefits:

- consistent HTTP responses
- clearer logs
- typed failure categories

## Mapping Errors To HTTP

The gateway turns:

- auth failures into `401`
- rate-limit failures into `429`
- missing routes into `404`
- upstream failures into `502`

## Common Mistakes

- using `unwrap()` in server code
- returning strings for every error instead of a typed enum
- losing context when converting errors

## Project Connection

Study:

- [`src/error.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/error.rs)
- [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs)
- [`src/proxy.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/proxy.rs)
