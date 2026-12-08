# Rust web service runtime rules

## Access and resource boundaries

- For protected operations, authenticate at entry points and enforce action and resource authorization in the use case so alternate entry points cannot bypass it. Derive actor and tenant scope from trusted context; apply it to reads and writes, including lists and bulk actions. Deny access unless permission is established. Test denied and cross-tenant access, assert denied writes leave state unchanged, and test the use case directly when alternate entry points exist.
- Set request size and resource limits at the HTTP boundary. Allowlist dynamic SQL structure such as sort columns. For user-controlled outbound URLs, enforce destination policy at connection time and after redirects.

## Reliability

- Bound remote calls, retry delays, and attempts within the operation deadline. Stop scheduling retries on cancellation or deadline expiry. Retry only transient, safely repeatable work, with one retry owner, capped attempts, and backoff with jitter where appropriate.
- Local cancellation does not prove remote work stopped. Treat ambiguous mutations as unknown; replay only after reconciliation establishes it is safe or under verified idempotency. For idempotent replay, reuse the same operation key and verify the receiver handles duplicates; a header alone is not enough. When changing retry behavior, test the time and attempt budgets, non-retryable errors, and that ambiguous mutations are not replayed unsafely.
- Bound queues and concurrency. Validate required configuration before accepting work. Where draining is needed, stop admission, signal workers, drain within a deadline, then flush logs and release resources. Define what happens to unfinished work. Separate liveness from readiness when probes are needed. Add circuit breakers or saturation metrics only for evidenced needs.
