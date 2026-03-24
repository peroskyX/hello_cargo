# Testing Rust Services

## Types Of Tests

- unit tests for isolated logic
- integration tests for whole-system behavior
- performance checks for latency and throughput intuition

## Unit Tests In This Project

Unit tests live next to the modules they validate:

- config validation
- auth verification
- load balancing
- rate limiting
- cache behavior

## Integration Tests

[`tests/gateway.rs`](/Users/peter/Desktop/Rust/hello_cargo/tests/gateway.rs) spins up:

- mock upstream servers
- the gateway itself
- real HTTP requests through the pipeline

That is how the project verifies reverse proxying, auth, load balancing, caching, and rate limiting together.

## Async Tests

Use `#[tokio::test]` when the test body needs async code.

```rust
#[tokio::test]
async fn test_name() {
    // async assertions
}
```

## Common Mistakes

- testing only happy paths
- relying on manual curl checks instead of automated tests
- not testing failure cases like `401`, `429`, and `502`
