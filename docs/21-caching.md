# Caching

## Why Gateways Cache

Caching reduces latency and shields upstreams from repeated identical work.

## Cache Design Questions

- what responses are cacheable
- what forms the cache key
- how long entries live
- how many entries are allowed
- whether authenticated content can be cached

## Chosen Policy

This project caches only successful `GET` responses and uses:

- method + URI as the cache key
- TTL expiration
- a maximum entry count
- conservative rules around authenticated routes

## Why Conservative Auth Policy Matters

Caching a private response and serving it to the wrong client is a serious bug. That is why the default policy avoids caching authenticated responses.

## In This Gateway

[`src/cache.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/cache.rs) stores cached responses in a hash map plus an eviction-order queue.

## Common Mistakes

- caching non-idempotent requests
- failing to expire entries
- using an incomplete cache key
- forgetting memory bounds
