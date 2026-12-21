---
paths:
  - "**/*.rs"
---

# Rust web architecture rules

- **Source layout:** Under `src/`, use only `domain`, `handlers`, `infrastructure`, `middleware`, `repositories`, `routes`, `services`, and `utils` as layer directories. Keep modules flat, except for colocated unit test suites and direct adapter directories under `infrastructure/` with a `mod.rs`.
- **Composition:** Use `main` to wire dependencies and coordinate startup and shutdown. Load validated configuration, initialize tracing, and initialize required dependencies with bounded waits before opening the HTTP listener. Inject shared services through router state. Run schema migrations separately from server startup.
- **Configuration:** Load typed settings in `config` with explicit source precedence. Default only absent values; fail startup on invalid values or missing required settings. Keep secrets out of diagnostics.
- **Infrastructure:** Construct shared clients and connection pools once per process in `infrastructure` and inject them where needed. Keep business queries and writes in repositories, not in infrastructure or handlers.
- **Health:** Keep liveness independent of external dependencies. Use a separate readiness endpoint with a deadline covering connection acquisition and the check itself. Return `503` if a required dependency fails the check, the deadline expires, or the instance is draining.
- **Shutdown:** On a termination signal, withdraw readiness and stop accepting new connections. Drain in-flight requests before closing shared clients and pools. Use one deadline for both steps, shorter than the deployment's termination grace period; report and exit if it expires.
- **Routes:** Register paths and HTTP methods in `routes/<feature>.rs`. Mount them under the existing API prefix in `routes/mod.rs`. Put cross-cutting policies in middleware rather than duplicating them in handlers.
- **Handlers:** Extract typed input, call the service, select the HTTP status, and serialize the response. Keep repository access and business decisions out of handlers.
- **Services:** Call request DTO validation, normalize input, and coordinate business operations. Use the injected repository and convert entities to response DTOs. Keep Axum extractors and HTTP status codes out of services.
- **Repositories:** Keep storage operations and data integrity checks here. Write parameterized runtime SQL in Rust repository modules; do not place standalone `.sql` files anywhere under `src/repositories/`, including unit test suites. Keep schema migrations in crate-root `migrations/`. Preserve the service–repository boundary when replacing the backend; in-memory storage is not required.
- **Dependency direction:** Route and middleware code must not access storage or raw infrastructure clients. Handlers use services or narrow read-only operational probes, not repositories or infrastructure factories. Repositories must not depend on services or HTTP. Keep shared helpers independent of application layers.
- **Shared request context:** Keep transport-neutral context used by middleware and handlers in `domain`. Middleware uses an injected policy dependency when it needs I/O; handlers read the context without depending on middleware implementation.
- **Outbound integrations:** Keep provider HTTP and SDK types in infrastructure adapters. Inject adapters at the composition root and return typed application outcomes to services.
- **Domain:** Separate entities, request DTOs, response DTOs, and typed errors into `domain/{entities,requests,responses,errors}`. Keep HTTP and persistence types out of domain code; map `AppError` at the HTTP boundary. Preserve `{data, timestamp}` for successful JSON responses and an empty body for `204`. Change the API contract only when explicitly requested.
- **Unit tests:** Keep small suites inline under `#[cfg(test)]`. Move long suites beside `<module>.rs` as `<module>_tests.rs`; split oversized suites into `<module>_tests/mod.rs` and behavior files directly in that directory, not under `tests/mod.rs`. Keep integration tests in crate-root `tests/`.
- **Production:** Preserve module boundaries without copying demo defaults such as permissive CORS or logging personal data. When adding an endpoint, verify validation, the HTTP status and response envelope, and the flow from route to repository.
