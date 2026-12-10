# Architecture reference

Read this reference before drafting target architecture guidance during bootstrap or reviewing dependency direction or test placement.

## Module map and dependency direction

The [bootstrap inventory](cargo-bootstrap.md#proposed-bootstrap-file-list) creates the starter module directories. Use this tree to place implementation files as features are added. Replace `<name>` with the relevant domain entity or feature name, `<endpoint>` with the HTTP route module name (not the URL), and `<use_case>` with the use-case name. The angle brackets are not part of the filenames. Follow the target's naming and versioning conventions.

```text
.
├── Cargo.toml
├── migrations/
│   ├── README.md                              # Bootstrap placeholder
│   └── <version>_<description>.sql             # Add only for a real schema change
├── src/
│   ├── api/v1/
│   │   ├── router.rs
│   │   └── routes/<endpoint>.rs
│   ├── domain/
│   │   ├── entities/<name>.rs                  # Unit tests in a colocated or separate test module
│   │   ├── services/<name>/<use_case>.rs       # Unit tests in a colocated or separate test module
│   │   └── repositories/<name>.rs
│   ├── infrastructure/
│   │   ├── config/
│   │   ├── logging.rs
│   │   ├── external/
│   │   └── db/
│   │       ├── pool.rs
│   │       └── <name>.rs
│   ├── shared/
│   ├── lib.rs
│   └── main.rs
└── tests/                                     # Integration tests at the package root
    ├── <endpoint>_http.rs                     # Example for a small HTTP suite
    └── <name>_sql.rs
```

When a standalone SQLx service first needs a PostgreSQL schema change, place versioned SQL in `migrations/` beside `Cargo.toml`. Bootstrap creates only `migrations/README.md`; add SQL files only for actual schema changes. Schema history stays separate from runtime queries and pool setup. Preserve an existing migration tool and layout unless asked to change them. See [Migrations](migrations.md) for setup, deployment, and verification.

| Owner | Responsibility and allowed dependency |
| --- | --- |
| `api/` | Router registers routes and middleware. Handlers own HTTP DTOs, validate transport input, call domain use cases, and map results/errors to responses. They do not call repositories directly or own business policy. |
| `domain/entities/` | Owns business types and invariants. Does not import adapters or framework types. |
| `domain/services/` | Owns use-case orchestration and business decisions. Uses entities and repository interfaces, never concrete adapters, pools, DB rows, driver errors, or HTTP responses. |
| `domain/repositories/` | Owns repository interfaces using business inputs, outputs, and errors. For new services, keep SQL and driver types out. |
| `infrastructure/` | Implements domain interfaces and owns runtime setup such as logging. Adapters depend on domain interfaces, not the reverse. |
| `infrastructure/config/` | Loads and validates runtime settings from configured sources. Supplies typed settings to the composition root without logging secret values. Does not create pools or clients or define business policy. |
| `infrastructure/external/` | Owns outbound clients and adapters for external services. Adapters depend on domain-owned interfaces and translate remote payloads and SDK errors into domain-facing types and errors. |
| `infrastructure/db/` | Owns database pool setup and, by default, SQL repository adapters. Adapters receive the configured pool, depend on domain repository interfaces, and own runtime queries, row mapping, and driver error translation. Keep schema migrations separate and preserve the existing SQL placement exception below. |
| `shared/` | Contains genuinely reusable types and helpers and does not import application layers. Keep feature-specific errors and helpers with their owner. |
| `lib.rs` / `main.rs` | The library declares modules. The binary assembles config, logging, pools, clients, repositories, use cases, and router. Keep queries and business policy out of `main.rs`. Prefer private or `pub(crate)` items within the library; expose only the API its binary or external callers and integration tests actually need. |

The `<endpoint>` handler maps the request to the input of `<use_case>`. The use case calls the repository interface for `<name>`. At runtime that call reaches the SQL adapter; in source code the adapter depends on the interface, not the reverse. Check both imports and method signatures when reviewing a boundary.

## Existing SQL placement exception

Preserve the existing SQL placement when the target intentionally places query execution and row/error mapping in `domain/repositories/` and pool setup in `infrastructure/db/`. In that layout, `infrastructure/db/` sets up and manages the pool, and the composition root passes it to the repository implementation. The repository does not open a pool or own business decisions; entities and services still depend only on business types and interfaces, never on driver types, the implementation, or infrastructure. Preserve this exception and the existing framework; do not migrate them implicitly. This is not the default for new services.

## Transaction boundaries

Define atomicity by business operation, not repository method count. When partial completion violates an invariant, execute dependent writes in one transaction. Prefer a narrow atomic repository operation over a generic Unit of Work. Keep transaction handles and driver errors behind the repository interface, even when preserving an existing SQL layout. Protect invariants under concurrent writes using database constraints, conditional updates, locking, or isolation suited to the invariant. Return success only after commit succeeds; a failed commit acknowledgement does not always prove rollback.

Do not keep a transaction open across unrelated network calls. A database rollback cannot undo a remote side effect. When a remote mutation may have happened despite a timeout, reconcile or use a verified idempotency contract before resubmitting.

Use a test database to verify committed state, rollback after an intermediate or final write fails, and invariant preservation under concurrent writes. Verify a commit failure produces no success response or completion event with `outcome: success`.

## Rules while developing

Validate untrusted data at the entry point and enforce business invariants in the domain. Use parameterized queries for SQL values. Keep secrets out of source and return stable client-facing errors without internal details. Propagate or handle failures explicitly instead of using `unwrap()` or `expect()` on request or worker paths.

## Tests by boundary

- **Domain:** Put unit tests in `#[cfg(test)]` modules near the code in `src/`. Keep a small suite in `#[cfg(test)] mod tests { ... }` in the same file, or declare `#[cfg(test)] mod tests;` and move a larger suite into a separate file without changing the public API. Exercise entity invariants and use-case outcomes with a fake behind the same repository interface used in production, when persistence is involved.
- **SQL adapter:** Use an integration test with a test database to verify queries, row mapping, and error translation. Do not treat a fake repository as proof that SQL works.
- **HTTP:** Build the router through the library's public API and send requests through the app in-process rather than calling handlers directly. This exercises routing and middleware as well as transport validation, authorization where applicable, status, and error mapping. Use a real process or network listener only when the test needs to cover startup, binding, or network behavior. Do not repeat the entire business-policy suite at the HTTP boundary.
- **Integration test layout:** Use the library's public API and place tests in `tests/` at the Cargo package root. For a small suite, use a top-level `.rs` file; each such file is a separate test target. When multiple route groups share a harness, group feature modules under one target, for example `tests/http/main.rs` with `<feature>.rs` modules beside it.
- **Fixtures and helpers:** Keep feature-specific fixtures beside their tests. Share helpers in a `support/` module within one target or in `tests/common/mod.rs` when multiple targets need them. A top-level `tests/common.rs` would become its own test target.
- **Target selection:** Use `cargo test --test <target>` to run a single integration target; add a test-name filter to narrow it further. Split HTTP, DB, or end-to-end suites into separate targets only when setup or execution needs to differ. Isolate external resources explicitly; separate targets do not isolate them.
- **Scope:** Create test files and directories only when adding real tests. Follow the target repository's coverage policy rather than imposing a threshold from this skill.

## Dependency defaults

For a new HTTP service, use `axum`, `tokio`, `tracing`, and `tracing-subscriber` as the starting stack. Add `serde` for serialization, `tower-http` only for middleware actually used, and `sqlx` only after SQL is a chosen requirement. Check current official crate documentation for versions, feature flags, and MSRV before changing `Cargo.toml`; this reference is not a version pin.

## Review lens

Check the actual import and call edges, not folder names. A `domain` module returning an Axum response or `sqlx::Error` has leaked an outer detail. A handler that queries a pool or embeds business rules has crossed a boundary. Cargo and `cargo check` do not enforce these intra-crate directions.
