# Cloudflare integration plan

## Requirements

Ship independently opt-in Queues and KV REST adapters without a demonstration feature, consumer process, migration, cloud provisioning, or changes to the public API.

## Architecture and system design

The crate exposes reusable provider adapters from infrastructure. The composition root initializes enabled clients without network I/O; feature services only receive the narrow capability they need. PostgreSQL remains authoritative. Lease identifiers belong to the transport and are not business idempotency keys.

## Technical design

Use a shared HTTPS client with a fixed production origin, deadlines, no automatic retry and no redirects. Use separate account-scoped credentials, validated locally, and bounded response decoding. Return typed sanitized errors and preserve queue settlement counts. The operator runbook owns provisioning and environment setup.

## Tasks and verification

1. Add failing startup and local HTTP contract tests.
2. Implement configuration and REST adapters; verify offline/default startup and contract paths.
3. Document staging/production setup and delivery/consistency tradeoffs; run tests, lint and targeted coverage, and review the changes.
