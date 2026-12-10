# Cargo bootstrap reference

Use this reference for `bootstrap` or when deciding whether a target is already initialized.

## Decision

- Before any writes, inspect `Cargo.toml` at the canonical target and in its ancestors. At the target, any manifest blocks bootstrap: distinguish an existing package, a workspace-only manifest, and a manifest you cannot classify. Do not propose editing it as part of bootstrap.
- If an ancestor manifest defines a package or workspace, stop. Bootstrap is for standalone packages; it must not change workspace membership, an ancestor manifest, or a shared lockfile. Stop if you cannot establish that initialization stays inside the target.
- Start a new service as one package with `src/lib.rs` and `src/main.rs`. Use a workspace only for a real independent build, dependency, ownership, release, or binary boundary.
- Set `edition = "2024"` explicitly. Do not invent `rust-version` until an MSRV policy is chosen and checked.
- An application commits `Cargo.lock`. `target/` is build output and belongs in `.gitignore`.
- Scaffold the module directories below. Add feature-specific files only when implementing their first real behavior.

## Proposed bootstrap file list

Display the canonical target path and list only the files that will be created. Use this inventory for a fresh target:

```text
Cargo.toml
Cargo.lock
src/main.rs
src/lib.rs
src/api/mod.rs
src/api/v1/mod.rs
src/api/v1/routes/mod.rs
src/domain/mod.rs
src/domain/entities/mod.rs
src/domain/services/mod.rs
src/domain/repositories/mod.rs
src/infrastructure/mod.rs
src/infrastructure/config/mod.rs
src/infrastructure/external/mod.rs
src/infrastructure/db/mod.rs
src/shared/mod.rs
docs/architecture.md
migrations/README.md
tests/README.md
```

Use `migrations/README.md` to explain that versioned schema changes belong in the application's migration directory once a database and migration tool are chosen. This is the only file bootstrap creates under `migrations/`; add no SQL files, migration tooling, or database dependencies and do not connect to a database.

Declare the four top-level modules in `src/lib.rs` and each scaffolded child in its parent's `mod.rs`. Keep declarations private unless an actual caller needs access. Use a module doc comment to describe the responsibility of each leaf module. Use `tests/README.md` to explain where integration tests belong; do not add a dummy test. Leave `router.rs`, `logging.rs`, `pool.rs`, and feature files for their first implementation. Do not install or modify project rules as part of bootstrap.

Preserve compatible existing files; propose any edits separately and wait for explicit approval. Check that planned write paths resolve inside the target.

Check the effective ignore rules for `target/`:

- If `target/` is already ignored, preserve the existing rules without adding a duplicate.
- If `target/` is not ignored and `.gitignore` is absent, include a new `.gitignore` containing `target/` in the creation list.
- If `.gitignore` exists but `target/` is not ignored, show a separate diff and wait for approval before changing it. If the edit is not approved, report that `target/` remains unignored.

## Initialize

Before requesting approval, validate the proposed Cargo package name; do not silently replace an invalid directory-derived name. Check existing sources for conflicts with the approved scaffold. After approval, run `cargo init --bin --edition 2024 --name <package-name> --vcs none` from the target only if its effects match the approved plan. Preserve compatible sources, add `src/lib.rs` if absent, and run `cargo generate-lockfile --offline` to generate a missing `Cargo.lock`; do not handwrite it. If a lockfile already exists, verify it with locked Cargo checks rather than rewriting it without approval. Check the `.gitignore` plan separately; do not rely on `--vcs none` to create it. Create the approved module scaffold without dependencies, an HTTP server, or feature implementations.

## Bootstrap checks

Cargo may write approved deliverables in the target and scratch files in exactly one fresh directory approved separately by canonical path. Do not create or reuse a scratch directory without that approval. For commands needing writable Cargo cache or build output, set `CARGO_HOME`, `CARGO_TARGET_DIR`, and `CARGO_BUILD_BUILD_DIR` as applicable to paths inside that directory, and check that effective configuration does not redirect writes elsewhere. Without approval or confinement, skip optional checks that need those writes. If initialization or lockfile generation cannot stay within approved paths, stop before initializing and report the blocker. Remove only the fresh directory created for this run, including after failures. Never clean a pre-existing `target/`.

```bash
cargo fmt --check
cargo metadata --offline --locked --no-deps --format-version 1
cargo check --offline --locked
cargo test --offline --locked
cargo clippy --offline --locked --all-targets --all-features -- -D warnings
```

Confirm metadata shows one standalone package, a binary and a library, and no external dependencies. Report skipped or failed checks and why. Bootstrap build checks are not read-only; do not run them during `review`. These checks validate the scaffold, not skill invocation, architecture direction, or future application behavior.
