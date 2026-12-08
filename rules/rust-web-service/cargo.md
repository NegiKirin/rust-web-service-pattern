# Rust web service Cargo rules

## Package and dependencies

- For a new standalone service, start with one Edition 2024 package. `Cargo.toml` defines the package and direct dependencies; the Cargo-generated `Cargo.lock` pins resolution and belongs in version control for the application. Keep `target/` ignored. Set `rust-version` only after deciding and verifying the minimum supported Rust version.
- Check manifests at the target and its ancestors before initializing a package. Do not bootstrap over an existing package or workspace or inside an enclosing Cargo project. Split a service into a workspace only for a concrete build, dependency, ownership, release, or binary boundary.
- Start the minimal scaffold without external dependencies. For new HTTP work, default to `axum`, `tokio`, `tracing`, and `tracing-subscriber`. Add `serde` for serialization, `tower-http` for middleware actually used, and `sqlx` only when SQL is required. Preserve an existing stack.
- Add a crate or enable a feature only for a concrete requirement. Check official crate documentation for versions, features, and minimum supported Rust version before changing `Cargo.toml`. Let Cargo update `Cargo.lock`; do not edit it by hand.

## Verification

- Run the package's required formatting, build, test, and lint checks. Prefer locked Cargo resolution when checking an application with an existing lockfile. Use `cargo test --test <target>` for a focused integration target; a top-level `.rs` file in `tests/` is a separate target.
- During bootstrap, keep generated build output in a fresh, approved temporary directory and leave pre-existing `target/` untouched. During read-only review, skip commands that would write generated files. Report skipped checks and why.
