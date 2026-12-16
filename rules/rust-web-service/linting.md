---
paths:
  - "**/*.rs"
---

# Rust linting rules

- Use safe Rust. Handle or propagate fallible operations in runtime code instead of calling `unwrap()`, `expect()`, or `panic!`.
- Release blocking lock guards and `RefCell` borrows before `.await`; use a smaller scope when needed.
- Finish executable paths before shipping: do not leave `todo!` or `unimplemented!`. Use structured tracing instead of `dbg!`, `println!`, or `eprintln!`; these restrictions also apply in tests.
- In test-only code, use assertions and allow `unwrap()`, `expect()`, or `panic!` when a failed fixture or invariant should fail the test. Keep that exception out of runtime helpers.
- Keep each `.rs` file under `src/` and `tests/` at or below 800 physical lines, including blank lines, comments, and inline tests. Aim for at most 50 lines per function in review; function length is not a lint gate.
- Run `cargo lint` from the crate root after changing Rust code when the project has the bundled lint runner. Otherwise, run `cargo clippy --locked --all-targets -- -D warnings`. Fix diagnostics without weakening the shared lint policy.
