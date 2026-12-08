# API security

Apply when changing public endpoints, authentication, authorization, or handling untrusted input. Follow the target's existing authentication, credential, and error-response policies. Add mechanisms only to meet a concrete requirement.

- For protected operations, authenticate at the entry point and authorize the requested action on the resource. A valid identity is not proof of permission. Derive tenant and actor scope from trusted context, not request parameters alone. Enforce scope for reads and writes, including lists and bulk actions. Default to denying access when policy cannot establish permission.
- Validate transport shape and size at the boundary. Enforce business invariants and authorization policy at the use-case boundary so alternate entry points cannot bypass them. Parameterize SQL values and allowlist any dynamic query structure.
- Bound body and upload sizes, pagination, and resource consumption. Choose timeouts, concurrency, and abuse limits from deployment policy and workload; do not invent universal values. Reject excess work predictably.
- Map errors to stable client-facing codes and safe messages. Keep driver details, stack traces, internal hosts, and secrets out of responses and logs. Use configured secret storage and validate required credentials at startup without printing them. Preserve the existing error envelope; adopt a different format only by explicit decision.
- When accepting user-controlled outbound URLs, enforce the destination policy at connection time and after redirects. Prefer approved destinations, block disallowed network ranges, and avoid forwarding credentials to untrusted destinations.

## Acceptance tests

Test authenticated allowed access, missing or invalid credentials, and a valid identity denied access to another owner's or tenant's resource. Verify denied writes leave state unchanged. Exercise applicable transport limits, domain validation from alternate entry points, outbound destination rejection, and error redaction. Keep tests defensive and confined to owned fixtures.
