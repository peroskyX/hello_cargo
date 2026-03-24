# Rate Limiting

## Why Gateways Rate Limit

Rate limiting protects upstreams from overload and enforces fairness. It also helps contain abuse.

## Common Algorithms

- fixed window
- sliding window
- token bucket
- leaky bucket

## Chosen Algorithm

This project uses a fixed-window limiter because it is easy to understand and implement.

Mental model:

- each client gets a counter for the current time window
- if the counter exceeds the configured maximum, reject the request with `429`

## Tradeoff

Fixed windows are simple, but they can allow bursts near window boundaries. That is acceptable for a learning-oriented v1.

## In This Gateway

[`src/rate_limit.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/rate_limit.rs) stores per-client counters in a map protected by an async mutex.

The server keys the limiter by route name and client IP.

## Common Mistakes

- rate limiting after expensive work is already done
- using a global counter instead of a per-client key
- forgetting concurrency protection on limiter state
