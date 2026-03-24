# Performance Basics

## Performance Mindset

High performance is not magic. It is usually the result of:

- fewer allocations
- less lock contention
- less unnecessary copying
- shorter critical paths
- clear measurement

## In Rust Services

Useful habits:

- use owned values only when necessary
- borrow data when possible
- keep lock scope short
- avoid blocking in async code
- add timeouts around external calls

## In This Gateway

Performance-oriented choices include:

- async request handling with Tokio
- atomic counters for round robin
- bounded cache size
- static config loaded once at startup
- short-circuiting cache hits before proxying

## What Not To Do

- optimize without measuring
- confuse concurrency with throughput
- add complexity before the simple design is correct

## Next Steps

After correctness is stable, explore:

- `cargo bench` alternatives
- load-generation tools such as `wrk` or `hey`
- tracing spans around each pipeline stage
