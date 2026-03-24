# Functions, Expressions, And Control Flow

## Functions

Rust functions declare parameter types and return types explicitly.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

The last line is an expression, so it becomes the return value.

## Statements Vs Expressions

- statement: does work
- expression: produces a value

```rust
let x = {
    let base = 4;
    base + 1
};
```

## Control Flow

Rust gives you `if`, `match`, `loop`, `while`, and `for`.

```rust
let label = if authenticated { "private" } else { "public" };
```

`match` is the most important one because it forces you to handle every case.

```rust
match maybe_route {
    Some(route) => route,
    None => return Err("no route"),
}
```

## Why It Matters In Backend Code

Gateway logic is mostly branching:

- if a route is missing, return `404`
- if auth fails, return `401`
- if rate limit trips, return `429`
- if cache has an entry, short-circuit the pipeline

## Project Connection

Read:

- [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs)
- [`src/error.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/error.rs)

The request handler is a sequence of functions and branch points. That is Rust control flow in a real service.
