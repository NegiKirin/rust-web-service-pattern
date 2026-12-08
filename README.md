# Rust Web Service Pattern

`rust-web-service-pattern` is a Claude Code skill for starting, extending, and reviewing Rust web services. It helps the agent decide where code belongs, which dependencies a change needs, and what to test. It is not a web framework or a runnable service template.

## Choose a mode

| Mode | Use it when | What to expect |
| --- | --- | --- |
| `bootstrap` | Starting a standalone service in a directory without a `Cargo.toml` that is not inside an existing Cargo package or workspace. | An approval request showing the resolved path and exact file list, followed by a minimal Cargo package and project-local guidance. |
| `develop` | Adding or fixing behavior in an existing service. | A focused test and the smallest change that makes it pass. The skill keeps the project's existing stack and architecture decisions unless a migration is requested. |
| `review` | Checking an existing service or proposed change without modifying it. | Findings ordered by severity with file and line evidence, plus a report of what could not be verified. |

## Install and run

1. Copy [`SKILL.md`](SKILL.md), [`references/`](references/), and [`rules/`](rules/) together into one of these locations:
   - **Personal:** `~/.claude/skills/rust-web-service-pattern/`
   - **Project-local:** `.claude/skills/rust-web-service-pattern/` in the project that hosts the skill.
2. In Claude Code, invoke the skill manually with an **absolute path to the target repository**, followed by exactly one mode. The target is the service you want to work on, not this skill bundle.

```text
/rust-web-service-pattern /absolute/path/to/new-service bootstrap
/rust-web-service-pattern /absolute/path/to/existing-service develop
/rust-web-service-pattern /absolute/path/to/existing-service review
```

For `develop`, describe the behavior you want to add or fix. For `review`, say which change or boundary you want checked. Installing the skill does not modify the target or install its rules; `bootstrap` copies the rules only after approval.

## What bootstrap leaves behind

```text
<target>/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── lib.rs
│   └── main.rs
├── docs/
│   └── architecture.md
└── .claude/rules/
    ├── rust-web-service.md
    ├── rust-web-service-architecture.md
    ├── rust-web-service-logging.md
    └── rust-web-service-cargo.md
```

Bootstrap creates one Rust Edition 2024 package with a binary, a library, and a Cargo-generated lockfile. It adds no external dependencies, empty feature modules, or HTTP server. It proposes `.gitignore` only if needed to ignore `target/`. Compatible files stay as they are; edits to existing files and any temporary directory needed for Cargo checks require separate approval.

The four copied rules state their guidance directly, so later sessions in the target project can use it without invoking the skill again. They guide the agent; they do not enforce architecture or replace tests.

## What the guidance covers

- [Cargo bootstrap](references/cargo-bootstrap.md): package layout, lockfiles, and verification without writing outside approved paths.
- [Architecture](references/architecture.md): handlers own HTTP, services own use cases, and infrastructure owns concrete adapters. Covers SQL placement, transaction boundaries, and unit versus integration tests.
- [HTTP](references/http.md): validation, response handling, and choosing when an HTTP request counts as complete for logging.
- [Security](references/security.md): access checks by resource and tenant, input limits, safe SQL, and redaction.
- [Reliability](references/reliability.md): deadlines, safe retries, bounded queues, and shutdown.
- [Logging](references/logging.md): one completion event per observed HTTP request outcome, with a JSON Lines schema and examples.

The skill consults the references relevant to the change. These are defaults, not a requirement to adopt a new stack or add production mechanisms before they are needed.

## Release checks

From a clean checkout of the candidate revision, verify that `SKILL.md` has valid YAML frontmatter, all seven references and four rule templates are present, and local links resolve. Use the [acceptance scenarios](references/acceptance-scenarios.md) to distinguish static checks from actual skill invocation, rule discovery, and observed agent behavior. Record any checks not run. Untracked files are not part of a release.
