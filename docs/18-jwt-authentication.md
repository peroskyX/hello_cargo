# JWT Authentication

## What A JWT Is

A JSON Web Token is a signed token containing claims. It is commonly sent in the `Authorization: Bearer ...` header.

## What Verification Means

Verification is more than checking that the header exists. It means:

- parsing the token
- verifying the signature
- checking expiration
- optionally checking issuer and audience

## Claims

Claims are the data inside the token.

```rust
#[derive(serde::Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}
```

`sub` often means subject or user identity. `exp` is the expiration timestamp.

## In This Gateway

[`src/auth.rs`](/Users/peter/Desktop/Rust/hello_cargo/src/auth.rs) builds a `JwtAuthenticator` from config and validates bearer tokens for protected routes.

After validation, the gateway adds the subject to upstream metadata with the `x-auth-sub` header.

## Common Mistakes

- treating any bearer token as valid
- forgetting to check expiration
- caching auth-protected responses without careful policy

## Security Note

The sample project uses an HMAC secret for simplicity. Real production gateways often use asymmetric keys, key rotation, and stronger claim policies.
