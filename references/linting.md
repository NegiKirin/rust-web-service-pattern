# Rust lint configuration

Use this reference when setting up linting in a Rust service, changing the lint policy, or verifying it locally. The starter already ships with `Cargo.toml` and `clippy.toml` configured; initialization only copies them. No CI workflow is required.

## Configure the crate

Use a Rust toolchain with Cargo and Clippy installed. In an existing crate, merge the lint tables into `Cargo.toml` rather than replacing the manifest:

```toml
[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
await_holding_lock = "deny"
await_holding_refcell_ref = "deny"
dbg_macro = "deny"
expect_used = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
todo = "deny"
unimplemented = "deny"
unwrap_used = "deny"
```

In `clippy.toml` at the crate root, enable only the test exceptions for panic-style assertions and fixture setup:

```toml
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
```

These exceptions apply to test functions or code Clippy recognizes as test-only. Scope test helpers accordingly; do not exempt shared runtime helpers. Debug output, direct stdout/stderr printing, and executable placeholders remain denied in tests. Additional must-use and numeric-cast lints are optional; do not enable entire opt-in lint groups as part of this baseline.

## Verify locally

From the crate root, with an up-to-date `Cargo.lock`, run:

```sh
cargo clippy --locked --all-targets -- -D warnings
```

The command checks test targets as well as runtime code and treats compiler and Clippy warnings as errors. If the crate supports multiple deployment feature sets, run the command for each supported set. Formatting, executing tests, and auditing dependencies are separate checks. The lint policy does not prove that runtime code cannot panic or that dependencies contain no `unsafe` code.
