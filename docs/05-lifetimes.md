# Lifetimes

## What Lifetimes Are

Lifetimes describe how long references are valid. Most of the time Rust infers them, so you do not write lifetime annotations yourself. You still need the mental model.

## Why They Exist

Without lifetimes, a function could accidentally return a reference to data that has already been dropped.

## Example

```rust
fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}
```

The annotation says: the returned reference is valid for as long as both input references are valid.

## In Practice

In application code, you often avoid explicit lifetimes by:

- returning owned values like `String`
- storing shared state in `Arc`
- cloning cheap handles when it improves clarity

## Common Mistakes

- thinking lifetimes change runtime behavior
- adding lifetime annotations before understanding ownership
- forcing references where owned values are simpler

## In This Gateway

You will not see many explicit lifetime annotations in the source. That is normal. The borrow checker is still using lifetimes under the hood whenever code borrows request headers, config, or cached entries.

## Project Connection

The key lesson is not “write lots of lifetimes.” The key lesson is “write code whose borrowing relationships are clear enough that the compiler can infer them.”
