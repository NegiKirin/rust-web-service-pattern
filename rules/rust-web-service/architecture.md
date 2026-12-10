# Rust web service architecture rules

Apply these boundaries when adding code or editing existing modules. Preserve the existing stack and intentional boundaries; report conflicts before changing the affected area. Create a module only when it has real code.

## Roles and dependency direction

| Module | Role and boundary |
| --- | --- |
| `api/` | The router registers routes and middleware. Handlers own HTTP DTOs, validate transport input, call domain use cases, and map results to responses. They do not query repositories directly or decide business policy. |
| `domain/entities/` | Owns business types and invariants. Does not depend on HTTP, database drivers, or adapters. |
| `domain/services/` | Orchestrates use cases and business decisions using entities and repository interfaces. Does not depend on pools, SQL rows, concrete adapters, driver errors, or HTTP responses. |
| `domain/repositories/` | Defines persistence interfaces with business inputs, outputs, and errors. Keep SQL and driver types out of this layer for new services. |
| `infrastructure/` | Implements domain interfaces and owns runtime setup such as logging. Adapters depend on domain interfaces, not the reverse. |
| `infrastructure/config/` | Loads and validates runtime settings, then supplies typed settings to the composition root. Does not create pools or clients, log secrets, or own business policy. |
| `infrastructure/external/` | Owns outbound clients and adapters. Adapters implement domain-owned interfaces and translate remote payloads and SDK errors into domain-facing types and errors. |
| `infrastructure/db/` | Owns pool setup and, by default, SQL repository adapters. Adapters implement domain repository interfaces, receive the configured pool, and handle runtime queries, row mapping, and driver error translation. Keep schema migrations separate and preserve the existing SQL placement exception below. |
| `shared/` | Holds genuinely reusable helpers and types. Does not import application layers; feature-specific helpers stay with their owners. |
| `src/lib.rs` | Declares modules and exposes only the API needed by the binary and external callers. Prefer private or `pub(crate)` items for internal code. |
| `src/main.rs` | Wires configuration, logging, pools, clients, repositories, use cases, and router. Keep business decisions and SQL out of the binary. |

Check imports and signatures: HTTP calls use cases; use cases depend on domain interfaces; infrastructure implements those interfaces.

When a use case needs an external service, use a domain-owned interface with business inputs, outputs, and errors. Implement the adapter in `infrastructure/` and translate SDK types and errors there. Add the interface only when a use case needs the integration.

For new services, keep SQL adapters in `infrastructure/`. If an existing service intentionally keeps SQL and row/error mapping in `domain/repositories/` and pool setup in `infrastructure/db/`, preserve that layout for new repositories unless asked to migrate it. Each concrete repository receives the configured pool and owns its queries and mapping, not pool creation or business policy. Entities and use cases still must not depend on the implementation or driver types.

Map domain failures to stable HTTP responses without exposing driver or SDK details. Route and worker code must handle recoverable errors instead of panicking through `unwrap()` or `expect()`.

## Feature placement

Place new endpoints with their existing route group and, if the API is versioned, with endpoints of the same version (for example, `api/v1/routes/<endpoint>.rs`). Place new use cases with their business feature (for example, `domain/services/<name>/<use_case>.rs`). Follow the service's naming and versioning conventions; these paths do not require adding versioning or empty modules.

## Schema migrations

- Follow the service's existing migration tool and layout. For a standalone PostgreSQL service using SQLx without an existing convention, keep versioned SQL in `migrations/` beside `Cargo.toml`. Commit schema changes there, separate from runtime queries and pool setup. Correct a migration already applied in a shared environment with a new migration.
- Keep one migration runner responsible for schema changes; do not add startup migration when a release job owns it. For rolling deployments, keep schema changes compatible with still-running versions. Add the new schema first, backfill and switch consumers, then remove the old schema in a later release. Check lock impact and transaction restrictions before shipping DDL.
- Verify affected SQL behavior on a fresh test database using the service's database engine and migration tooling. Also test upgrades from the previous schema with representative data when changing existing data or relying on rolling-deploy compatibility.

## Transaction boundaries

- Define atomicity by business operation. Group dependent writes in one transaction when partial completion is invalid. Prefer a narrow atomic repository operation; keep driver transaction handles and errors out of business interfaces.
- Protect invariants against concurrent writes. Report success only after commit succeeds; do not assume a failed commit acknowledgement proves rollback. Avoid unrelated network calls inside transactions. Database rollback cannot reverse a remote side effect.
- Use a test database to verify committed state, rollback after a failed write, and concurrent invariant preservation. Verify commit failure never produces a success response or success log.

## Tests by boundary

- Keep domain unit tests near the code in `src/`: use `#[cfg(test)] mod tests { ... }` for a small suite or `#[cfg(test)] mod tests;` for a separate test file. Do not widen the public API to split unit tests. Test invariants and use-case behavior; use a fake repository when testing application behavior that needs persistence.
- Test SQL queries, row mapping, and error translation against a test database.
- Test HTTP validation, applicable authorization, status, and error mapping by building the router through the library's public API and sending requests through the app in-process, not by calling handlers directly. Use a real process or listener when testing startup, binding, or network behavior.
- Use package-root `tests/` for integration tests through the public API. When multiple route groups share a harness, group tests by feature under one target such as `tests/http/main.rs`. Split suites into separate targets only when their setup or execution needs differ. Keep feature-specific fixtures with their tests and use `tests/common/mod.rs` for helpers shared by multiple targets. Isolate external resources explicitly.
