# HTTP lifecycle

Apply when adding or changing routes, middleware, request limits, response handling, or streaming. Preserve the existing framework and API contract.

## Request and response boundaries

- Establish an operation-local request ID, trace context, and monotonic timer at the HTTP boundary. Place the completion observer so it sees rejections from limits, authentication, authorization, and decoding within the service. Verify the actual middleware order; responses generated outside the service are outside its observable scope.
- Let HTTP map transport and use-case errors to stable status codes and safe responses in one consistent place. Keep business decisions and database access out of handlers. Use the resolved route template when available.
- Give one observer ownership of the canonical completion event. Multiple callbacks may report observations to that owner; they must not emit competing completion events.
- Document the completion point. For ordinary REST, response-ready is acceptable: it does not prove the response body was sent or received. For body-complete tracking, finalize once on end-of-stream, observed body failure, or observed cancellation. Preserve the actual response status if already known; do not invent a status if no response exists.
- For SSE, streaming responses, or upgraded connections, define whether the HTTP event covers the handshake or the body lifetime. Use separate session diagnostics when tracking an upgraded connection after its handshake. Do not emit a second HTTP completion event for an already finalized request.

## Acceptance tests

Exercise successful response creation, malformed input, and applicable middleware rejection or dependency failure. Assert one canonical event, actual status only, and a route template or no route. Trigger multiple observations for the same failure and check deduplication. For supported lifecycle paths, test timeout before response, observed disconnect, and body failure after a response was created. Under response-ready semantics, a later body failure may be a diagnostic, not a second completion. Under body-complete semantics it must not be recorded as success.
