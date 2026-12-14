---
paths:
  - "**/*.rs"
---

# Production JSON REST API rules

## Every endpoint

- Define the HTTP method, path, accepted input, success status, response schema, and expected failures. Keep `GET` free of requested state changes. Preserve existing public contracts unless a breaking change is approved.
- Extract typed input and validate it before side effects. Bound accepted request bodies and reject unsupported content types. Return meaningful HTTP statuses; keep `{data, timestamp}` for JSON success, `AppError` for application errors, and no body for `204`.
- Give errors stable codes and safe messages. Keep secrets, personal data, and internal details out of error bodies and request logs. Treat malformed input and business conflicts as distinct failures.
- Test the wire contract: status, headers when relevant, response body, and failure cases. Check that rejected writes have no side effects.

## When applicable

- For protected operations, authenticate the caller and authorize the operation on the specific resource or tenant. CORS is not authorization.
- For lists, bound page size and define deterministic ordering with a unique tie-breaker. For costly operations, set suitable timeouts, quotas, or concurrency limits.
- If retries can duplicate side effects, define idempotency and test replay behavior. If concurrent writes can lose changes, use atomic updates or enforce a precondition.
- For browser cross-origin access, explicitly allow trusted origins. For incompatible changes, plan a version or migration with a deprecation window.
