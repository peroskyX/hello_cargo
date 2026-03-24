# Traits, Generics, And Derives

## Traits

Traits define shared behavior.

```rust
trait Render {
    fn render(&self) -> String;
}
```

Rust uses traits everywhere: formatting, cloning, serialization, async conversions, and more.

## Generics

Generics let code work over many types.

```rust
fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}
```

## Derive Macros

Many useful traits can be generated automatically:

```rust
#[derive(Debug, Clone)]
struct RouteConfig {
    name: String,
}
```

This project also derives `Deserialize` and `Serialize` for config and JWT claim types.

## Why It Matters Here

- `Clone` helps duplicate small config and response values safely
- `Debug` helps logging and debugging
- `Deserialize` converts TOML into typed structs
- `Serialize` helps in tests and responses

## Common Mistakes

- deriving `Clone` on everything without thinking about cost
- confusing traits with inheritance
- making traits before a simple function would do

## Project Connection

Read:

- [`src/config.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/config.rs)
- [`src/auth.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/auth.rs)
- [`src/cache.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/cache.rs)
