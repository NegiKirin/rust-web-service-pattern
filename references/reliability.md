# Reliability

Apply when adding or changing remote calls, retries, workers, shutdown, or resource limits. Select policies for the workload; bootstrap adds none of these mechanisms or dependencies.

## Remote operations

- Bound remote calls and respect the remaining operation deadline across work, retry delays, and attempts. Stop scheduling attempts when the operation is cancelled or its budget expires. Local cancellation does not prove remote work stopped.
- Retry only transient failures and safely repeatable operations. Assign one retry owner to avoid multiplying attempts across layers. Bound attempts and elapsed time, use capped backoff with jitter where appropriate, and honor a supported `Retry-After` only if it fits the deadline. Do not retry ordinary input, permission, or business-rule failures.
- Treat timeouts and lost responses after submission as potentially unknown outcomes. For mutations, reuse a stable operation key across attempts with a deduplication contract that handles concurrent duplicates and key reuse with a different payload. A header alone does not establish idempotency. If safe repetition is not guaranteed, reconcile the outcome before resubmitting or report it as unknown.

## Admission and process lifecycle

- Bound queue depth, concurrency, and downstream resource usage. Choose whether to wait within the deadline or reject excess work; avoid silently dropping accepted work.
- Validate required configuration before accepting work. For deployed services that need draining, stop admission, transition readiness as appropriate, signal workers, wait within a shutdown deadline, then flush logs and release resources. Define what happens to unfinished work.
- Where probes are needed, distinguish process liveness from readiness to accept work. A transient dependency failure may affect readiness when that dependency is required; do not turn every dependency outage into a process restart.
- Add circuit breakers only when evidence shows recurring failures need isolation. Define recovery and test it. Add bounded-cardinality metrics for the failure or saturation signals needed to operate the chosen policy; avoid new infrastructure without a requirement.

## Acceptance tests

Use controlled time and fake dependencies where possible. Verify deadline and attempt budgets, no retries for permanent errors, deduplication under concurrent repeats, and unknown outcomes that do not trigger unsafe replay. Exercise configured queue saturation, invalid startup configuration, readiness transitions, and bounded shutdown with in-flight work. Test breaker recovery only if a breaker is introduced.
