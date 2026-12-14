---
paths:
  - "**/*.rs"
---

# Rust linting rules

- Use safe Rust. Handle or propagate fallible operations in runtime code instead of calling `unwrap()`, `expect()`, or `panic!`.
- Release blocking lock guards and `RefCell` borrows before `.await`; use a smaller scope when needed.
- Finish executable paths before shipping: do not leave `todo!` or `unimplemented!`. Use structured tracing instead of `dbg!`, `println!`, or `eprintln!`; these restrictions also apply in tests.
- In test-only code, use assertions and allow `unwrap()`, `expect()`, or `panic!` when a failed fixture or invariant should fail the test. Keep that exception out of runtime helpers.
- Run `cargo clippy --locked --all-targets -- -D warnings` from the crate root after changing Rust code. Fix diagnostics without weakening the shared lint policy.
