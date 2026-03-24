# HTTP Server And Client Concepts

## Server Side

An HTTP server accepts requests and returns responses. In this project, Axum handles incoming traffic.

Important pieces:

- method
- path
- query string
- headers
- body
- status code

## Client Side

A gateway is both a server and a client. It receives a client request, then makes an upstream request with `reqwest`.

## Reverse Proxy Basics

A reverse proxy:

1. accepts client traffic
2. chooses an upstream
3. forwards the request
4. returns the upstream response

## Important Details

- preserve request method and path
- forward selected headers
- avoid hop-by-hop headers like `connection`
- add forwarding metadata such as `x-forwarded-for`

## In This Gateway

Server code lives in [`src/server.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/server.rs). Proxy-forwarding code lives in [`src/proxy.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/proxy.rs).

## Common Mistakes

- forwarding headers blindly
- forgetting timeouts
- accidentally changing status codes or response bodies
