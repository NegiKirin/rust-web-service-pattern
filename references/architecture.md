# Layered Rust web architecture

Use this reference to decide where a change belongs in a layered Axum service. The same boundaries apply to queries, state changes, and operational endpoints. A feature only needs the layers it actually uses.

## Directory structure

```text
.
├── Cargo.toml
├── migrations/  # optional: versioned schema changes
└── src/
    ├── main.rs
    ├── config.rs
    ├── infrastructure/
    │   ├── mod.rs
    │   └── db.rs  # when the service uses a database
    ├── domain/
    │   ├── mod.rs
    │   ├── entities.rs
    │   ├── requests.rs
    │   ├── responses.rs
    │   └── errors.rs
    ├── routes/
    │   ├── mod.rs
    │   └── <feature>.rs
    ├── handlers/
    │   ├── mod.rs
    │   └── <feature>.rs
    ├── services/
    │   ├── mod.rs
    │   └── <feature>.rs
    ├── repositories/
    │   ├── mod.rs
    │   └── <feature>.rs
    ├── middleware/
    │   ├── mod.rs
    │   └── <policy>.rs
    └── utils/
        └── mod.rs
```

`<feature>` and `<policy>` are placeholders for module names. Add a feature file only in the layers that the feature uses; for example, a stateless endpoint may need only a route and handler.

The eight layer directories above are the only production directories directly under `src/`. Keep modules as sibling `.rs` files within each layer. Use a direct `src/infrastructure/<adapter>/` directory with a `mod.rs` and sibling Rust files when an adapter needs multiple modules. Colocated unit test suites are the other directory exception. For example, `src/routes/v2/` and `src/repositories/queries/` are not valid; use module files in the existing layers instead.

Keep parameterized runtime SQL in Rust repository modules. The source-layout lint rejects standalone `.sql` files anywhere under `src/repositories/`, including unit test suites, regardless of extension case. Crate-root `migrations/` remains available for versioned SQL migrations, and crate-root `tests/` is outside the source-layout scan.

## Module responsibilities

| Module | Responsibility |
| --- | --- |
| `main` | Composition root. Assemble dependencies and the router, and coordinate listener startup and shutdown. |
| `config` | Load and validate typed runtime settings. Define source precedence explicitly, use defaults for absent values only, and fail startup on invalid values or missing required settings. Keep secrets out of diagnostics. |
| `infrastructure` | Construct and configure shared external clients or connection pools, and provide bounded connectivity checks. Keep business queries and writes in repositories. |
| `routes` | Register paths, methods, and handlers. Compose feature routers under the existing API prefix, supply shared state, and attach middleware at the appropriate scope. |
| `handlers` | Extract typed path, query, body, and state values. Call the service and translate the outcome into an HTTP status and response body. |
| `services` | Validate and normalize inputs, enforce business rules, coordinate dependencies, and convert entities into response DTOs. Keep HTTP status selection out of this layer. |
| `repositories` | Encapsulate storage queries and writes. Enforce storage-level invariants at the point of mutation and return typed outcomes to the service. |
| `domain` | Separate entities, request DTOs, response DTOs, and application errors. Entities represent business data; DTOs represent the API contract. |
| `middleware` | Apply cross-cutting HTTP policies such as tracing, correlation IDs, and CORS without duplicating them in handlers. |
| `utils` | Hold shared helpers that are independent of feature-specific rules. |

## Dependency wiring

Construct shared clients and pools once per process and inject them into repositories or operational checks that need them. Inject repositories into services and supply shared services through router state, using `Arc` where ownership is shared. Routes select handlers; business handlers depend on services rather than storage; services depend on repositories rather than storage details. Do not create pools in request handlers or add an empty service or repository for a stateless endpoint.

## Layer dependency matrix

The matrix describes direct dependencies between production modules. Same-layer references are allowed; add a layer only when a feature needs it. Use the composition root to resolve dependencies the consuming layer should not construct.

| Source | Collaborates with | Keep out |
| --- | --- | --- |
| `routes`, `middleware` | Routes select handlers, attach middleware, and pass injected state; operational routing can carry a read-only probe. | Repositories, storage drivers, and raw infrastructure clients or factories. |
| `handlers` | Domain DTOs and errors, injected services, and a narrow read-only probe for operational checks. | Routes, middleware, repositories, storage drivers, and other direct infrastructure access. |
| `services` | Domain types, repositories, and narrow integration interfaces. | Routes, handlers, middleware, incoming HTTP types, and storage drivers. |
| `repositories` | Domain types and injected storage dependencies. | Services and the incoming HTTP boundary, including routes, handlers, and middleware. |
| `domain` | Other domain modules and general-purpose value/serialization libraries. | Configuration, orchestration, HTTP transport, and persistence dependencies. |
| `utils` | General-purpose libraries and other independent helpers. | Application layers, HTTP transport, and storage dependencies. |

The starter checks direct source references for these boundaries, not the resolved Rust dependency graph. Keep HTTP error conversion in the transport boundary and client initialization in infrastructure. Verify runtime behavior with tests rather than inferring it from source patterns.

### Adding features at the boundary

- **Shared request context:** Put transport-neutral identity or request context in `domain` when both middleware and handlers use it. Middleware attaches the context; handlers extract it through the HTTP boundary. Keep HTTP extractors out of `domain`. If middleware needs I/O to enforce a policy, inject a service or a narrow policy interface; do not give middleware the client or repository.
- **Outbound integrations:** Put provider-specific HTTP requests, status handling, and SDK types in an adapter under `infrastructure`. The calling service owns the integration interface when a separate interface is needed. The adapter maps provider responses to typed application outcomes, and `main` wires it in. Keep incoming HTTP mapping in handlers and database operations in repositories.

## Unit test layout

Keep small unit tests inline in a `#[cfg(test)]` module. When inline tests make a source file too long, move them to a sibling `<module>_tests.rs`. For example, in `routes/health.rs` declare:

```rust
#[cfg(test)]
#[path = "health_tests.rs"]
mod health_tests;
```

If the separate suite outgrows the project's file-length limit or becomes difficult to navigate, replace `health_tests.rs` with a directory of the same name and change the path to `health_tests/mod.rs`:

```text
src/routes/
├── health.rs
└── health_tests/
    ├── mod.rs       # mod liveness; mod readiness;
    ├── liveness.rs
    └── readiness.rs
```

Split by behavior and put test files directly next to `mod.rs`. `cargo lint-arch` requires `<module>.rs` next to `<module>_tests.rs` or `<module>_tests/` under `src/` and rejects subdirectories inside `<module>_tests/`, including `<module>_tests/tests/`. This validates paths, not Rust module declarations or file length. The `#[cfg(test)]` declaration keeps the suite out of production builds; it does not exempt separate files from the architecture scan.

Keep integration tests under crate-root `tests/`. If an integration target needs multiple files, move `tests/<suite>.rs` to `tests/<suite>/main.rs` and declare the behavior modules from there.

## Service lifecycle

1. **Start:** Load and validate configuration, initialize tracing, and initialize required dependencies with bounded waits. Assemble repositories, services, and routes before opening the HTTP listener. If a required dependency fails to initialize, report a safe diagnostic and exit without listening. Apply schema changes separately from server startup; see [Migration architecture](migrations.md).
2. **Probe:** Keep liveness independent of external dependencies. Use a separate readiness endpoint to check whether the instance can serve traffic. Bound the entire dependency check, including connection acquisition and the operation itself. Return `503` when a required check fails, times out, or the instance is draining. A connectivity check does not establish schema compatibility.
3. **Shut down:** On a termination signal, mark the instance unready and stop accepting new connections. Let in-flight requests drain before closing shared pools and clients they still need. Use one deadline starting at the signal for both draining and cleanup. If it expires, report the timeout and exit rather than waiting indefinitely. Keep the application deadline shorter than the deployment's termination grace period.

## Request flows

- **Read:** Extract typed input, validate query parameters, and call the service. The service retrieves the data it needs through a repository, maps results to response DTOs, and returns a typed outcome. For lists, bound page size and use stable ordering when clients paginate.
- **Write:** Extract the request DTO, validate and normalize the input in the service, and apply business rules. Make the repository responsible for durable writes and storage-level integrity. If a write depends on the current state, keep its integrity checks and mutation atomic where required.
- **Errors:** Distinguish malformed requests rejected by extractors from application failures reported by services or repositories. Map typed application errors consistently at the HTTP boundary. Return useful client errors without exposing internal details or sensitive data.

## HTTP contract and operational boundaries

Use the existing `{data, timestamp}` envelope for successful JSON responses and the shared `AppError` mapping for application errors. Return no body for `204`. Keep request and response DTOs separate from persistence types so storage changes do not silently change the wire contract.

Configure CORS, authentication, authorization, and rate limits according to deployment needs rather than copying demo defaults. Keep correlation and request tracing in middleware, and exclude secrets and unnecessary personal data from logs. Choose storage based on durability and concurrency requirements; the repository boundary does not prescribe a backend.
