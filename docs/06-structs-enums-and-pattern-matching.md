# Structs, Enums, And Pattern Matching

## Structs

Structs group related data together.

```rust
struct ServerConfig {
    listen_addr: String,
    request_timeout_ms: u64,
}
```

This is better than passing loose arguments everywhere.

## Enums

Enums model one of several possible states.

```rust
enum Outcome {
    Allowed,
    Rejected,
}
```

Rust enums become much more powerful when they hold data.

```rust
enum AuthResult {
    Authenticated(String),
    MissingToken,
    InvalidToken(String),
}
```

## Option And Result

These are two of Rust’s most important enums.

- `Option<T>`: value may or may not exist
- `Result<T, E>`: operation may succeed or fail

```rust
let maybe_jwt = config.jwt.as_ref();
```

## Pattern Matching

```rust
match maybe_jwt {
    Some(jwt) => println!("{}", jwt.secret),
    None => println!("no JWT configured"),
}
```

## In This Gateway

The entire config layer uses structs. Optional auth configuration uses `Option`. Request handling uses `Result` heavily. Error handling centers around the `GatewayError` enum.

## Project Connection

Read:

- [`src/config.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/config.rs)
- [`src/error.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/error.rs)
- [`src/auth.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/auth.rs)
