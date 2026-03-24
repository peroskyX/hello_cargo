# Serialization And Config Parsing

## Serialization Concepts

Serialization turns in-memory data into a format like JSON or TOML. Deserialization does the reverse.

Rust commonly uses Serde for both.

## Why Config Should Be Typed

Typed config gives you:

- validation at startup
- clear field names
- fewer runtime surprises
- IDE support and compiler help

## Example

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct ServerConfig {
    listen_addr: String,
}
```

Serde can deserialize this from TOML.

## In This Gateway

[`src/config.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/config.rs) defines typed structs for:

- server settings
- JWT settings
- rate-limit settings
- cache settings
- upstream pools
- routes

Startup validation catches misconfigured routes and missing upstream pools before the server accepts traffic.

## Sample Config File

See [`config/gateway.toml`](/Users/peter/Desktop/Rust/hello_cargo/config/gateway.toml).

## Common Mistakes

- accepting unvalidated config
- using untyped maps everywhere
- hiding defaults so users cannot predict behavior
