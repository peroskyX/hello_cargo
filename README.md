# Rust API Gateway

`hello_cargo` is a learning-first Rust project that grows into a practical API gateway. The codebase implements reverse proxying, JWT authentication, per-IP rate limiting, round-robin load balancing, response caching, and structured logging, while the `docs/` directory explains the Rust concepts used to build each part.

## Features

- Async HTTP server built on Tokio and Axum
- Reverse proxy to one or more upstream services
- Static config file for routes, pools, cache, auth, and rate limits
- JWT bearer-token validation
- Per-client-IP rate limiting
- Round-robin load balancing
- `GET` response caching with TTL and capacity limits
- Health and readiness endpoints
- Unit and integration tests

## Prerequisites

- Rust toolchain installed through `rustup`
- A recent stable toolchain that supports Edition 2024

Install Rust:

```bash
curl https://sh.rustup.rs -sSf | sh
rustup default stable
rustc --version
cargo --version
```

## Project Layout

- [`src/main.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/main.rs): binary entrypoint
- [`src/lib.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/lib.rs): crate root and shared exports
- [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs): request pipeline and Axum server
- [`src/proxy.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/proxy.rs): reverse proxy logic
- [`src/auth.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/auth.rs): JWT verification
- [`src/rate_limit.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/rate_limit.rs): fixed-window limiter
- [`src/load_balance.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/load_balance.rs): round-robin selection
- [`src/cache.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/cache.rs): response caching
- [`config/gateway.toml`](/Users/peter/Desktop/Rust/hello_cargo/config/gateway.toml): sample local config
- [`docs/README.md`](/Users/peter/Desktop/Rust/hello_cargo/docs/README.md): learning path

## Setup

1. Clone the repo and enter the project directory.
2. Review [`config/gateway.toml`](/Users/peter/Desktop/Rust/hello_cargo/config/gateway.toml).
3. Change the JWT secret and upstream backend addresses for your environment.
4. Start one or more upstream services on the configured ports.

The gateway reads `config/gateway.toml` by default. To use a different file:

```bash
export GATEWAY_CONFIG=path/to/your-config.toml
```

## Run The Gateway

```bash
cargo run
```

You should then have:

- `GET /health`
- `GET /ready`
- proxied routes such as `GET /api/public/...`

## Sample Config

The sample config ships with two routes:

- `/api/public` proxies without JWT and allows caching
- `/api/private` requires a valid bearer token

It also ships with one upstream pool named `api` and two backend entries for round-robin distribution.

## Exercise The Gateway

Start two mock upstreams on ports `4001` and `4002`, then send requests through the gateway.

Public request:

```bash
curl -i http://127.0.0.1:3000/api/public/hello
```

Private request with JWT:

```bash
curl -i \
  -H "Authorization: Bearer YOUR_TOKEN_HERE" \
  http://127.0.0.1:3000/api/private/hello
```

Health check:

```bash
curl -i http://127.0.0.1:3000/health
```

## Test The Project

Run all tests:

```bash
cargo test
```

Run one integration test file:

```bash
cargo test --test gateway
```

## Learn Rust Through This Repo

Start with [`docs/README.md`](/Users/peter/Desktop/Rust/hello_cargo/docs/README.md). The docs are concept-first and beginner-friendly:

1. core Rust syntax and ownership
2. structs, enums, traits, collections, and modules
3. concurrency and async Rust
4. HTTP, middleware, config, auth, caching, and performance
5. testing and observability

Each topic page includes isolated Rust snippets plus examples tied back to the gateway code.
