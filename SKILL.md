---
name: rust-web-service-pattern
description: >-
  Bootstrap, develop, or review a Rust web service in an explicitly named
  repository. Invoke manually with a target path and one flow: bootstrap,
  develop, or review.
disable-model-invocation: true
argument-hint: "<repo-path> <bootstrap|develop|review>"
---

# Rust web service

Use the documented invocation order `/rust-web-service-pattern <absolute-repo-path> <bootstrap|develop|review>`. Require the user to name the target repository and exactly one flow. Resolve the target to a canonical absolute path and display it before any write. Write only approved paths inside that target. For bootstrap Cargo commands, the sole exception is one fresh temporary directory with its own explicit approval. Read the target's existing guidance, Cargo files, and relevant ADRs before deciding anything.

## Guardrails

- Confirm the resolved absolute target path before any write. Never infer it from the source skill repository.
- Bind approval to the exact displayed file list. If the list or resolved path changes, present it again and obtain approval again.
- Read the target state before proposing files. Bootstrap only an uninitialized, standalone target.
- Preserve compatible existing files. For a conflicting file, show a separate diff and wait for explicit approval before applying it. Never replace an existing file wholesale.
- Let decisions recorded in the target repository win over defaults here. If mandatory guidance conflicts or target documents disagree, report the conflict and stop the affected change.
- Keep the change narrow. Add tests for changed behavior. Do not introduce a framework, database driver, OpenTelemetry exporter, workspace, empty module, or migration without a concrete requirement.
- Report each check as passed, failed, skipped, or not applicable. Label static/manual inspection separately from an actual invocation of this skill.

## Flow selection

Choose exactly one flow from the user's input. If the flow is missing or ambiguous, ask before reading beyond basic target identification.

### Bootstrap

1. Read the [Cargo bootstrap reference](references/cargo-bootstrap.md). Verify that all four rule templates listed there are readable under `rules/rust-web-service/` next to this `SKILL.md`; stop before writing if any is missing or unreadable. Inspect the target for manifests, existing sources, ignore rules, agent guidance, and relevant ADRs.
2. Stop without writing if the target has `Cargo.toml` or is inside an existing Cargo package or workspace. Explain the reason and offer `develop` or `review` for the existing project. Also stop before initializing if required writes cannot be confined to the approved paths.
3. Display the canonical target path and exact files to create. Check effective ignore rules before listing `.gitignore`. Show any edit to an existing file as a separate diff; approval of new files does not approve that edit. Include any temporary build-output directory in the approval request, separately from the files to deliver.
4. After approval, follow the Cargo bootstrap reference to create one Edition 2024 package with binary and library targets, a Cargo-generated lockfile, and no external dependencies.
5. Copy the four approved rule templates from the bundled `rules/rust-web-service/` directory to the target's `.claude/rules/rust-web-service/`, keeping each filename as listed in the Cargo bootstrap reference. Each installed rule states its guidance directly without referring to other documents. Separately, use the [architecture reference](references/architecture.md) to draft `docs/architecture.md` with module responsibilities, dependency direction, default SQL placement, the documented existing-repo exception, dependency defaults, and tests by boundary. Preserve compatible files and stop on conflicts.
6. Run the bootstrap checks in the Cargo reference. Confine build output to the approved temporary directory, remove that directory after the checks, and report each result or reason for skipping. The `review` flow remains read-only.

Completion: only approved deliverables and separately approved edits remain, existing build output is unchanged, and no temporary output remains. Cargo metadata should confirm one package with both targets and no external dependencies; report any verification that could not be completed.

### Develop

1. Read target guidance and relevant architecture decisions. Identify the requested behavior and its public seam before editing.
2. Before writing code, apply the reference routing below. Choose tests for each affected boundary; apply production patterns only where the behavior requires them.
3. Write a failing behavior test first, then the smallest implementation, then rerun the focused and relevant repository checks. Do not refactor unrelated code.
4. For new HTTP, default to `axum`, `tokio`, `tracing`, and `tracing-subscriber`; add `serde` for serialization, `tower-http` for required middleware, and `sqlx` only after SQL is chosen. Verify crate versions, features, and MSRV against current official docs at implementation time.
5. Keep handlers at the HTTP boundary, use cases free of framework and driver types, and repository interfaces on the business side when starting new SQL work. Preserve the existing stack and SQL placement unless the user requests a migration.
6. When the logging reference applies, implement its completion event and verify serialized output at the affected boundary using its acceptance tests.

Completion: the requested behavior has a focused test, the smallest in-scope diff, dependency decisions are evidenced, and checks plus skipped checks are reported.

### Review

1. Read-only inspect the target's guidance, Cargo metadata, changed files, tests, and relevant boundaries. Avoid write-producing Cargo actions; prefer metadata and inspection commands.
2. Report findings with file and line evidence, ordered by severity. Check dependency direction manually; Cargo checks do not enforce module import direction within one crate.
3. Apply the reference routing below to the changed boundaries. Check for missing behavior tests, accidental stack changes, unvalidated inputs, unsafe SQL construction, and leaked secrets. Verify applicable production guarantees from the diff and existing evidence without running write-producing checks.
4. Do not edit files. State what was inspected, what could not be verified, and which checks were or were not run. Label static/manual review as distinct from an actual skill invocation.

Completion: the target filesystem is unchanged and every finding has evidence or is explicitly marked unverified.

## References

Read only the references required by the active flow and its applicable steps:

- Bootstrap or package/workspace decisions: [references/cargo-bootstrap.md](references/cargo-bootstrap.md)
- Application modules, SQL writes, or atomic business operations: [Architecture](references/architecture.md).
- HTTP routes, middleware, request lifecycle, or response handling: [HTTP](references/http.md).
- Authentication, authorization, untrusted input, or public endpoints: [Security](references/security.md).
- Remote dependencies, retries, workers, shutdown, or resource limits: [Reliability](references/reliability.md).
- New HTTP entry points, or changes to logging, tracing, completion points, or outcome handling: [Logging](references/logging.md).
- Acceptance and temporary-repository checks: [references/acceptance-scenarios.md](references/acceptance-scenarios.md)

These references are bundled with the skill. Do not depend on paths in the source repository or on the skill being installed after the session.
