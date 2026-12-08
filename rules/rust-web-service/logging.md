# Rust web service logging rules

Check completion logging when adding or changing HTTP routes, middleware, timeouts, response bodies, or streaming, even if the task does not mention logs. Apply these rules also to changes in logging, tracing, or outcome handling.

## Event ownership and outcomes

- The HTTP adapter emits one JSON Lines completion event per request with an observed terminal outcome, independent of trace sampling. Cover early rejections, dependency failures, and observable timeouts or cancellations.
- Emit the final outcome after retries; record attempt count and distinguish retry exhaustion. Attempt diagnostics do not replace the completion event. Keep one owner for the redacted error chain; other layers propagate context.
- Distinguish expected client or policy rejection from service failure. A `4xx` alone is not an `ERROR`. Report success only after completion and any required transaction commit or accepted side effect. Never invent an HTTP status when no response exists.

Establish request-local context and verify the actual middleware order: one completion observer must see rejections from limits, authentication, authorization, and decoding within the service. Other callbacks report observations to that owner without emitting a second completion event.

Pick and document response-ready or body-complete semantics. Response-ready does not prove delivery; a later body failure may be diagnostic but must not emit a second completion. With body tracking, finalize once on end-of-stream, observed body failure, or observed cancellation; body failure is not success. For upgraded connections, separate session diagnostics from handshake completion. Keep an already observed response status; omit status if no response exists.

## Completion schema

Use this JSON Lines completion schema for new services. Preserve an existing service's schema unless a migration is explicitly requested. Omit optional fields when not applicable rather than emitting `null` or placeholders.

| Fields | JSON types and values |
| --- | --- |
| `timestamp`, `service`, `environment`, `version` | Required strings. Use an RFC 3339 UTC timestamp ending in `Z`; the remaining values identify the deployed service. |
| `level`, `event`, `outcome` | Required strings. `level`: `INFO`, `WARN`, or `ERROR`. `event`: `http.request.completed`. `outcome`: `success`, `rejected`, `failure`, `timeout`, `cancelled`, or `ignored`. |
| `duration_ms` | Required nonnegative integer elapsed milliseconds measured using a monotonic clock. |
| `request_id`, `method`, `route`, `status` | `request_id` is a required nonempty opaque string; `method` is a string when known. `route` is the resolved template string, never a raw URI; `status` is an integer from the actual response. Omit unknown method, route, and status. |
| `error`, `attempt_count`, `retry_exhausted` | `error` is an object with a stable `type` string from a service-defined allowlist; required for `failure` and `timeout`, otherwise optional. Where retry policy applies, include integer `attempt_count` and boolean `retry_exhausted`. |
| `trace_id`, `span_id` | Optional strings, only from real trace context. |

Keep `request_id` stable within the operation even when export is disabled. Validate incoming trace context against the boundary's trust policy before continuing it; do not let client sampling flags force export.

## Privacy and delivery

- Allowlist fields and redact messages, fields, and nested errors before serialization, including retries and fallback. Exclude raw bodies, headers, cookies, credentials, payment payloads, database rows, and untrusted error chains. Escape control characters so each record occupies one parseable line.
- Default to JSON Lines on stdout. OpenTelemetry export is opt-in. If buffering or export exists, define overflow, failure, and shutdown behavior and separately signal dropped records or pipeline failures. Logging failures should not change the business outcome by default.

## Verification

Capture and parse serialized logs for success and applicable failure outcomes. Verify event count, field types, real status and trace data, nonnegative duration, and no success before commit. Test secret sentinels in inputs and nested errors, operation isolation under concurrency, and applicable fallback, overflow, failure, and shutdown behavior.
