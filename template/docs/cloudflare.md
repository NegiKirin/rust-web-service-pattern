# Cloudflare Queues and Workers KV

Both integrations are disabled by default and can be enabled independently. The Axum server stays on its native runtime. It validates enabled settings and constructs clients at startup without contacting Cloudflare. It does not start a consumer, install a Worker, or change liveness or PostgreSQL readiness. The initializer only copies these files.

## Provision and configure

1. Create separate staging and production resources. [Create a queue](https://developers.cloudflare.com/queues/get-started/), record its queue ID, and [configure a dead-letter queue](https://developers.cloudflare.com/queues/configuration/dead-letter-queues/) through the consumer configuration. Choose one [consumer mode](https://developers.cloudflare.com/queues/configuration/pull-consumers/) per queue: HTTP pull or a Worker consumer. Enable consumption only when a real handler is deployed.
2. [Create a KV namespace](https://developers.cloudflare.com/kv/get-started/) and record its namespace ID. Keep application records in PostgreSQL; KV holds only derived data that can be stale or rebuilt.
3. Use separate [account-scoped API tokens](https://developers.cloudflare.com/fundamentals/api/reference/permissions/) for Queues and KV. Queue publish needs `Queues Edit`; HTTP pull and settlement need Queues read and write permissions. Use `Workers KV Storage Read`, `Workers KV Storage Write`, or both according to the operations in use. Scope tokens to the intended accounts and store them in the deployment secret manager. Never commit them or include them in diagnostic output.
4. Set the variables below for each integration being enabled. The production API origin is fixed to `https://api.cloudflare.com`; startup does not verify permissions or resource existence.

| Integration | Enable | Account and resource IDs | Injected secret |
| --- | --- | --- | --- |
| Queues | `APP_CLOUDFLARE__QUEUES__ENABLED=true` | `APP_CLOUDFLARE__QUEUES__ACCOUNT_ID`, `APP_CLOUDFLARE__QUEUES__QUEUE_ID` | `CLOUDFLARE_QUEUES_API_TOKEN` |
| KV | `APP_CLOUDFLARE__KV__ENABLED=true` | `APP_CLOUDFLARE__KV__ACCOUNT_ID`, `APP_CLOUDFLARE__KV__NAMESPACE_ID` | `CLOUDFLARE_KV_API_TOKEN` |

## Wire a feature

Use the enabled adapter constructed in `main`. Inject only the capability a feature needs into its service; if separating the service from the provider is needed, define a narrow application interface and map transport details in infrastructure. Do not put the client in router state or call it from handlers.

- **Queues:** `push` publishes JSON. `pull` returns leased deliveries; `body_bytes` decodes the provider's content-type encoding. `settle` accepts acknowledgements and delayed redelivery requests. Check the returned counts and warnings even after HTTP success: a settlement may apply only to part of the batch. A lease ID is for settlement only; use a stable application event ID for idempotency. Acknowledge after the durable effect commits, and assume duplicates and no FIFO ordering. If a database write must reliably result in a message, add a transactional outbox with that feature.
- **KV:** `get` returns raw bytes. An HTTP 404 is a typed status error, not a confirmed cache miss: it may indicate a missing key or a misconfigured resource. Verify the namespace with a known staging key, and keep 404s observable if a feature falls back to PostgreSQL. `put` accepts an optional expiration TTL in seconds (minimum 60); `delete` does not guarantee immediate global invalidation. Never use KV as a lock, idempotency store, or source for decisions that require current data.
- **Failures:** Requests use a 2-second connect deadline and a 5-second overall deadline, including body reads. The client does not follow redirects or automatically retry. Timeout or transport failure can leave the outcome unknown; blindly repeating a push can publish duplicates. Use operation-specific backoff, cap any `Retry-After` delay, and retry only when safe. Keep token, payload, value, key, and lease data out of logs.

## Verify before rollout

`cargo test --locked --lib` and `cargo test --locked --test startup` uses local HTTP stubs and does not require cloud credentials. `cargo lint` runs Clippy and architecture checks. Before production, use isolated staging resources to confirm token permissions, push/pull and partial settlement behavior, retry/DLQ routing, KV read/write/expiration, and acceptable stale-read behavior. Monitor timeouts, rate limits, queue backlog age and DLQ activity; treat KV 404s after a deploy as a possible configuration issue rather than assuming every one is a cache miss.
