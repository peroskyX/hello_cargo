# Observability

## What Observability Means

Observability is how you understand a running system from the outside. The basics are:

- logs
- metrics
- traces
- clear error surfaces

## Why It Matters For A Gateway

Gateways sit in front of many services. When something breaks, you need to answer:

- did the request reach the gateway
- which route matched
- was auth rejected
- was the request rate-limited
- which backend handled it
- was the response cached

## In This Project

The crate initializes tracing in [`src/lib.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/lib.rs). Startup and runtime events can be extended with structured fields.

The gateway also exposes:

- `/health`
- `/ready`

These are basic operational endpoints.

## Common Mistakes

- logging too little
- logging secrets
- treating health checks as full diagnostics
- failing to distinguish client errors from upstream failures

## Good Habit

Whenever you add a new subsystem, ask:

- what can fail
- what signal will tell me it failed
- what should the client see
