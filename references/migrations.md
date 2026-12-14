# Schema migrations

Use this reference when designing or reviewing a change to database schema, migration tooling, or rollout order. Preserve the target's database, tool, and migration layout unless explicitly changing them.

## Boundaries

- **Migration history:** Keep versioned changes in a dedicated directory, separate from runtime queries and models. The order must be reproducible, whether the runner discovers versioned files or uses an explicit registry. Once a migration has run in a shared environment, correct it with a new migration rather than editing, renaming, or deleting it.
- **Runner:** Use a separate command or job to apply pending migrations and record their status. Keep schema changes out of HTTP handlers, repositories, and normal web startup. Ensure only one runner acts on the same schema at a time. Give the runner schema privileges and give the web process only the runtime privileges it needs when the backend supports this separation.
- **Rollout:** Apply compatible changes before switching traffic. During a rolling release, add new structures first, backfill and switch readers or writers as needed, and remove old structures only after older consumers and the rollback window are gone.

## Failure and recovery

Check lock duration, transaction behavior, and partial-failure recovery for the target's tool and backend. For large or destructive changes, document the expected runtime, operational limits, and recovery plan before running. Stop rollout when migration fails; inspect history and actual schema before retrying. Reverting an application release is not the same as undoing schema changes, and reversing DDL cannot recover lost data. Keep destructive reset commands confined to disposable databases.

## Verification and review

Apply the full history to a disposable empty database and verify the runner reports no pending changes on a second run. For changes to an existing schema, also test upgrades from the previous released schema with representative data. Verify constraints, backfills, and compatibility with all application versions that may still serve traffic.

In read-only review, inspect migration changes, ordering and runner ownership, deployment configuration, and existing test evidence. Do not connect to a database or execute migration commands; report missing evidence as unverified.
