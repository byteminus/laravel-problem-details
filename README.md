# Laravel Problem Details

Return [RFC 9457](https://www.rfc-editor.org/rfc/rfc9457.html) JSON responses from Laravel Rust handlers. The crate provides typed HTTP error responses, optional problem fields, and custom JSON extensions.

## Install

Requires Laravel Rust 0.2 and Rust 1.99 or later.

```sh
cargo add laravel-problem-details --git https://github.com/byteminus/laravel-problem-details --tag v1.0.0
```

## Use in a Laravel app

Add the provider to the existing application builder in `src/app.rs`.

```rust
.with_providers(|providers| {
    providers.add(laravel_problem_details::ProblemDetailsProvider);
})
```

Return a typed problem from an API handler.

```rust
use laravel::axum::http::StatusCode;
use laravel_problem_details::Problem;

async fn inventory() -> laravel::Result<&'static str> {
    Err(Problem::new(StatusCode::CONFLICT)?
        .with_type("https://example.com/problems/item-reserved", "Item reserved")
        .with_detail("The item has already been reserved.")
        .into_laravel_error())
}
```

The response uses HTTP `409 Conflict` and `Content-Type: application/problem+json`.

```json
{
  "type": "https://example.com/problems/item-reserved",
  "title": "Item reserved",
  "status": 409,
  "detail": "The item has already been reserved."
}
```

Call `with_instance` with a URI reference that identifies this occurrence. Use `insert_extension` to add a JSON member such as a field name or public request identifier. The provider renders explicitly returned `Problem` errors, so existing Laravel error handlers continue handling other error types. A handler can also return a `Problem` directly through Axum's `IntoResponse`.

The type and instance values are caller-supplied URI references. Keep every problem field safe for clients, and put private diagnostics in server logs.

## Develop

Run the integration test in an embedded Laravel application with `cargo test --all-targets`. Run the standalone example with `cargo run --example inventory`.

## License

MIT
