# Rust web service rules

## Development

- Inspect the existing layout before editing. Preserve intentional project decisions and report conflicting instructions before changing the affected area.
- For a feature or fix, identify the observable behavior and write a focused test first. Confirm it fails for the intended reason, make the smallest implementation, then rerun the relevant checks. Keep unrelated edits out of the diff.
- Keep secrets out of source, logs, and client responses.

## Security

- For protected operations, authenticate at entry points and authorize the action on the resource. Derive actor and tenant scope from trusted context; enforce object access on reads and writes. Test denied and cross-tenant cases, including unchanged state for denied writes.
- Validate transport shape and size at entry points and enforce business invariants in use cases. Parameterize SQL, bound request and resource consumption, and return stable errors without internal details. For user-controlled outbound URLs, enforce destination policy at connection time and after redirects.

## Reliability

- Bound remote calls and retries within the operation deadline. Retry only transient, safely repeatable operations; use one retry owner, capped attempts, and backoff with jitter where appropriate. Treat ambiguous remote mutations as unknown; resubmit only with verified idempotency or after reconciliation establishes that replay is safe.
- Bound queues and concurrency. Validate required configuration before accepting work. Where draining is needed, stop admission, signal workers, drain within a deadline, then flush logs and release resources. Separate liveness from readiness when probes are needed. Add circuit breakers or saturation metrics only for evidenced needs.

## Verification

- Run focused tests and the repo's required formatting, lint, and test checks. Review the diff for scope and boundary violations; a passing build does not verify dependency direction.
- Report checks that passed, failed, or were skipped. Give the reason for each skipped check.
