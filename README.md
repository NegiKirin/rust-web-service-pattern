# Rust Web Service Pattern

`rust-web-service-pattern` provides a Claude Code skill for bootstrapping and reviewing Rust web services, plus separate project rules for everyday development. It is not a web framework or a runnable service template.

## Choose a mode

| Mode | Use it when | What to expect |
| --- | --- | --- |
| `bootstrap` | Starting a standalone service in a directory without a `Cargo.toml` that is not inside an existing Cargo package or workspace. | An approval request showing the resolved path and exact file list, followed by a minimal Cargo package and project-local guidance. |
| `review` | Checking an existing service or proposed change without modifying it. | Findings ordered by severity with file and line evidence, plus a report of what could not be verified. |

## Install and run

1. Copy [`SKILL.md`](SKILL.md) and [`references/`](references/) together into one of these locations:
   - **Personal:** `~/.claude/skills/rust-web-service-pattern/`
   - **Project-local:** `.claude/skills/rust-web-service-pattern/` in the project that hosts the skill.
2. In Claude Code, invoke the skill manually with an **absolute path to the target repository**, followed by exactly one mode. The target is the service you want to work on, not this skill bundle.

```text
/rust-web-service-pattern /absolute/path/to/new-service bootstrap
/rust-web-service-pattern /absolute/path/to/existing-service review
```

For `review`, say which change or boundary you want checked.

## What bootstrap leaves behind

```text
<target>/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── api/v1/routes/
│   ├── domain/{entities,services,repositories}/
│   ├── infrastructure/{config,external,db}/
│   └── shared/
├── docs/architecture.md
├── migrations/README.md
└── tests/README.md
```

Bootstrap creates one Rust Edition 2024 package with binary and library targets and a Cargo-generated lockfile. The starter directories contain `mod.rs` files; see the [exact file inventory](references/cargo-bootstrap.md#proposed-bootstrap-file-list). Bootstrap adds no external dependencies, HTTP server, database implementation, or sample feature. It proposes `.gitignore` only if needed to ignore `target/`. Compatible files stay as they are; edits to existing files and any temporary directory needed for Cargo checks require separate approval.

## Everyday development without the skill

Bootstrap does not install rules. Copy the four files from [`rules/rust-web-service/`](rules/rust-web-service/) into the target's `.claude/rules/rust-web-service/` once, then open a session in the target and request features or fixes normally. When upgrading an earlier installation, replace its old `general.md` with `service-runtime.md` rather than keeping both. These rules cover Rust web service boundaries and complement the target's own development policies; they do not require ECC.

## What the guidance covers

- [Cargo bootstrap](references/cargo-bootstrap.md): package layout, lockfiles, and verification without writing outside approved paths.
- [Architecture](references/architecture.md): handlers own HTTP, services own use cases, and infrastructure owns concrete adapters. Covers SQL placement, transaction boundaries, and unit versus integration tests.
- [Migrations](references/migrations.md): PostgreSQL and SQLx migration layout, deployment, and verification.
- [HTTP](references/http.md): validation, response handling, and choosing when an HTTP request counts as complete for logging.
- [Security](references/security.md): access checks by resource and tenant, input limits, safe SQL, and redaction.
- [Reliability](references/reliability.md): deadlines, safe retries, bounded queues, and shutdown.
- [Logging](references/logging.md): one completion event per observed HTTP request outcome, with a JSON Lines schema and examples.

The skill consults the references relevant to the change. These are defaults, not a requirement to adopt a new stack or add production mechanisms before they are needed.

## Release checks

From a clean checkout of the candidate revision, verify that `SKILL.md` has valid YAML frontmatter, every file listed in its References section and all four rule templates are present, and local links resolve. Use the [maintainer acceptance scenarios](docs/acceptance-scenarios.md) to distinguish static checks from actual skill invocation, rule discovery, and observed agent behavior. Record any checks not run. Untracked files are not part of a release.
