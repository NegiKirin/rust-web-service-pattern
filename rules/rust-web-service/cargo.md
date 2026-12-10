# Rust web service Cargo rules

## Package and dependencies

- Keep the application's Cargo-generated `Cargo.lock` in version control and keep `target/` ignored. Set or change `rust-version` only after deciding and verifying the minimum supported Rust version.
- Split a service into a workspace only for a concrete build, dependency, ownership, release, or binary boundary.
- For new HTTP work, default to `axum`, `tokio`, `tracing`, and `tracing-subscriber`. Add `serde` for serialization, `tower-http` for middleware actually used, and `sqlx` only when SQL is required. Preserve an existing stack.
- Add a crate or enable a feature only for a concrete requirement. Check official crate documentation for versions, features, and minimum supported Rust version before changing `Cargo.toml`. Let Cargo update `Cargo.lock`; do not edit it by hand.

## Verification

- Use locked Cargo resolution for checks that resolve dependencies when the application has a lockfile. Use `cargo test --test <target>` for a focused integration target; a top-level `.rs` file in `tests/` is a separate target.