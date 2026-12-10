# PostgreSQL migrations with SQLx

Use this reference when an application adds PostgreSQL schema changes with SQLx or when reviewing changes to schema, migration tooling, or rollout. Preserve the target's existing migration tool and layout unless a migration between tools is explicitly requested. Bootstrap creates `migrations/README.md` as a placeholder. It does not install a driver or CLI, create SQL migration files, or connect to a database.

## Layout and local setup

For a standalone SQLx application, keep `migrations/<version>_<description>.sql` beside `Cargo.toml`. Commit this schema history. Keep runtime queries, row mapping, and pool setup in `src/infrastructure/db/` by default; domain interfaces do not expose SQLx types. In an existing workspace, identify the package and migration directory that own the schema before changing either.

Pin `sqlx-cli` in the target's tooling and verify its version and features against the [SQLx CLI documentation](https://github.com/transact-rs/sqlx/tree/main/sqlx-cli). Use a disposable PostgreSQL database or the project's dedicated local database. Supply `DATABASE_URL` from local configuration or a secret manager; keep credentials out of Git and logs. From the package root, the local workflow is:

```bash
sqlx migrate add <description>
# Write and review the SQL before applying it.
sqlx migrate run
sqlx migrate info
```

Use the configured migration path if the target does not use `migrations/`. Once a migration has run in a shared environment, add a new migration to correct it rather than editing, renaming, or deleting the applied file.

## Deployment

- Prefer one release job to apply migrations before a compatible rollout. Give that job the required schema privileges; give the application only the privileges it needs at runtime. Stop rollout on migration failure. Do not add a second migration runner in application startup.
- If the target intentionally embeds migrations with [`sqlx::migrate!`](https://docs.rs/sqlx/latest/sqlx/macro.migrate.html), resolve the directory relative to the invoking package's `Cargo.toml`. On stable Rust, make the Cargo build script watch that directory so newly added SQL files trigger a rebuild. The build script watches files; it does not connect to a database. For startup execution, verify coordination across replicas and finish migration before accepting traffic.
- For rolling deployments, expand the schema compatibly, backfill and switch readers or writers as needed, then remove the old schema in a later release after old consumers and the rollback window are gone. Assess lock duration, table size, and transaction restrictions; for example, [`CREATE INDEX CONCURRENTLY`](https://www.postgresql.org/docs/current/sql-createindex.html) cannot run inside a transaction block. A down migration does not restore lost data; plan recovery separately.

## Verification and read-only review

- In CI, apply migrations to a fresh PostgreSQL test database and run affected SQL integration tests. For changes to existing data or rolling-deploy compatibility, also test upgrading from the prior schema with representative data. Verify constraints, backfill outcomes, and applicable old/new app compatibility.
- If the app commits offline query metadata for `query!` or `query_as!`, use `cargo sqlx prepare --check` against a test database with the migrated schema. `.sqlx/` is query metadata, not migration history.
- During `review`, inspect the SQL diff, migration paths, runner and deployment configuration, and existing test evidence. Check that applied files are unchanged, one runner owns schema changes, and compatibility and failure handling are covered. Do not connect to a database or run migration, revert, or metadata preparation commands. Report checks without evidence as unverified.
