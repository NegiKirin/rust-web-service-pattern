# Designing production REST APIs

Use this reference when designing a new HTTP contract, changing an existing one, or reviewing an endpoint with retries, pagination, or protected resources.

## Define the contract

Specify the method and path, accepted media type, required and optional inputs, success status, response schema, and client-visible errors. Use resource-oriented paths. Use `201` when an operation creates a resource and include `Location` when it has an addressable URI. Use `202` for work accepted but not complete; expose how clients can check progress. A `204` response has no body.

Keep the existing `{data, timestamp}` JSON success envelope. Use the shared `AppError` mapping for application errors. Keep stable machine-readable codes separate from safe human-readable messages. Distinguish invalid input, missing resources, and state conflicts. Document framework extractor rejections too; they can occur before a handler runs. Do not silently change their format for existing clients.

## Design for real clients

| Situation | Decide before implementation |
| --- | --- |
| Retried write | Decide whether retrying is safe. For an idempotency key, scope it to the caller and operation, bind it to the request, and store the outcome consistently with the side effect. Define expiry and reject reuse with different input. |
| Concurrent update | Use an atomic storage operation when possible. For client-managed edits, consider `ETag` and `If-Match`; reject stale preconditions with `412` instead of overwriting newer state. |
| Paginated list | Document defaults, maximum size, sort order, and termination. Sort with a unique tie-breaker. Use cursor pagination when offset pagination cannot provide the traversal guarantees clients need. |
| Protected resource | Decide who can act on each resource and tenant. Check access for each operation, including list and bulk requests. Use `401` for missing or invalid authentication and `403` for denied access unless the contract intentionally conceals resource existence. |
| Expensive operation | Define body, page, execution, and concurrency limits appropriate to the endpoint. Document throttling and when clients can retry. |
| Existing clients | Treat removed fields, changed meanings or types, and changed status or error codes as potential breaking changes. Test against the previous contract. Version or migrate incompatible changes with a documented transition. |

## Verify the failure path

Exercise success, malformed input, business validation, and each expected application error through the HTTP boundary. Check that rejected writes do not mutate state. Where applicable, test authorization across resources, duplicate retries, stale writes, page boundaries, and oversized input. Inspect representative response bodies and logs for secrets, personal data, and internal details.
