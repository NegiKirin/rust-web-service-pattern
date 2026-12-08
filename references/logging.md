# Logging reference

Use this reference when adding a deployed HTTP or Telegram entry point, changing its logging, tracing, or outcome handling, or reviewing observability.

## Completion event

The HTTP or Telegram adapter owns one canonical JSON Lines completion event per request or received update with an observed terminal outcome. Cover early middleware rejections, dependency failures, observable timeouts and cancellations, and ignored, unsupported, or duplicate Telegram updates. Emit one final outcome after retries; include attempt count and distinguish retry exhaustion when applicable. Attempt diagnostics do not replace the completion event. Keep completion events independent of trace sampling.

Classify expected client or policy rejection separately from service and dependency failure; an HTTP `4xx` alone does not warrant `ERROR`. Log success after the operation finishes and only after any required transaction commits or outbound side effect returns an accepted result. If a connection closes before a response exists, record the observed abort without inventing a status.

## Event schema and correlation

Use this JSON Lines completion schema for new services. Preserve an existing service's schema unless a migration is explicitly requested. Omit optional fields when not applicable rather than emitting `null` or placeholders.

| Fields | JSON types and values |
| --- | --- |
| `timestamp`, `service`, `environment`, `version` | Required strings. Use an RFC 3339 UTC timestamp ending in `Z`; the remaining values identify the deployed service. |
| `level`, `event`, `outcome` | Required strings. `level`: `INFO`, `WARN`, or `ERROR`. `event`: `http.request.completed` or `telegram.update.completed`. `outcome`: `success`, `rejected`, `failure`, `timeout`, `cancelled`, or `ignored`. |
| `duration_ms` | Required nonnegative integer elapsed milliseconds measured using a monotonic clock. |
| `request_id`, `method`, `route`, `status` | HTTP only. `request_id` is a required nonempty opaque string; `method` is a string when known. `route` is the resolved template string, never a raw URI; `status` is an integer from the actual response. Omit unknown method, route, and status. |
| `update_id`, `update_kind` | Telegram only. `update_id` is the integer from the received update; omit it if unavailable. `update_kind` is a bounded string from the adapter's supported kinds or `unknown`. |
| `error`, `attempt_count`, `retry_exhausted` | `error` is an object with a stable `type` string from a service-defined allowlist; required for `failure` and `timeout`, otherwise optional. Where retry policy applies, include integer `attempt_count` and boolean `retry_exhausted`. |
| `trace_id`, `span_id` | Optional strings, only from real trace context. |

Keep `request_id` for HTTP or `update_id` for Telegram stable across the operation, even with export disabled. Keep context local to each operation, not in shared mutable state. Emit trace/span IDs only from real trace context. When distributed tracing is required, validate incoming trace context and apply the boundary's trust policy before continuing it; discard invalid or untrusted context and do not let client sampling flags force export.

## Privacy and failure paths

Allowlist fields and redact messages, fields, and nested error sources before serialization, including on retry and fallback paths. Never serialize raw requests, response bodies, headers, cookies, tokens, passwords, payment payloads, bot tokens, database rows, or untrusted error chains. JSON-escape control characters so each event remains one parseable line. Keep one owner for the redacted full error chain; other layers pass context upward.

## Production defaults

Default to JSON Lines on stdout with OpenTelemetry export disabled. Keep Telegram and exporters opt-in. If a writer, buffer, or exporter can fail or fill up, define the failure, overflow, and shutdown behavior. Signal dropped records or pipeline failures separately; logging failure must not change the business outcome by default. Any fallback follows the same redaction and JSON Lines rules.

## Acceptance tests

Capture serialized output for success, early rejection, dependency failure, and supported timeout, cancellation, retry, or Telegram-specific outcomes. Assert one completion event per observed outcome, schema and field types, actual status and trace fields only, non-negative duration in the declared unit, and no success before commit or accepted side effect.

Pass secret sentinels through inputs and nested errors on applicable paths, including fallback if configured. Assert that output contains no raw sentinel and that control characters cannot create an extra record. Run concurrent operations with distinct IDs and verify logs retain the correct context. Where buffering or export is configured, exercise failure, overflow, and shutdown against the chosen policy.
