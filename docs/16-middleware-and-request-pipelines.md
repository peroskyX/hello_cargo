# Middleware And Request Pipelines

## The Concept

A request pipeline is a sequence of stages. Each stage can:

- inspect the request
- reject it
- enrich it
- forward it
- short-circuit the rest of the pipeline

## Pipeline In This Gateway

The gateway follows this order:

1. route match
2. JWT authentication
3. rate limiting
4. cache lookup
5. backend selection
6. reverse proxy
7. cache store

## Why The Order Matters

- auth must happen before protected traffic reaches upstreams
- rate limits should stop excess traffic early
- cache lookup should happen before proxying
- cache store should happen only after a successful response

## Example Thinking

If rate limiting happened after proxying, the upstream would still do work for requests that should have been rejected. That defeats the point of a gateway.

## In This Gateway

Follow the main handler in [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs).

## Common Mistakes

- mixing pipeline stages together until no boundaries remain
- caching responses before checking whether they should be cached
- making middleware order accidental rather than explicit
