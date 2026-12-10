---
name: rust-web-service-pattern
description: >-
  Bootstrap or review a Rust web service in an explicitly named repository.
  Invoke manually with a target path and either bootstrap or review.
disable-model-invocation: true
argument-hint: "<repo-path> <bootstrap|review>"
---

# Rust web service

Use the documented invocation order `/rust-web-service-pattern <absolute-repo-path> <bootstrap|review>`. Require the user to name the target repository and exactly one flow. Resolve the target to a canonical absolute path and display it before any write. Write only approved paths inside that target. For bootstrap Cargo commands, the sole exception is one fresh temporary directory with its own explicit approval. Read the target's existing guidance, Cargo files, and relevant ADRs before deciding anything.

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

1. Read the [Cargo bootstrap reference](references/cargo-bootstrap.md) for the scaffold inventory and the [architecture reference](references/architecture.md) for module responsibilities. Inspect the target for manifests, existing sources, ignore rules, agent guidance, and relevant ADRs. Bootstrap does not require bundled rule templates and leaves the target's `.claude/rules/` unchanged.
2. Stop without writing if the target has `Cargo.toml` or is inside an existing Cargo package or workspace. Explain the reason. For the existing project, suggest a normal coding request or offer `review` for read-only inspection. Also stop before initializing if required writes cannot be confined to the approved paths.
3. Display the canonical target path and exact files to create. Check effective ignore rules before listing `.gitignore`. Show any edit to an existing file as a separate diff; approval of new files does not approve that edit. Include any temporary build-output directory in the approval request, separately from the files to deliver.
4. After approval, follow the Cargo bootstrap reference to create one Edition 2024 package with binary and library targets, a Cargo-generated lockfile, and the module scaffold without external dependencies.
5. Use the architecture reference to draft `docs/architecture.md` with module responsibilities, dependency direction, default SQL placement, the documented existing-repo exception, dependency defaults, and tests by boundary. Preserve compatible files and stop on conflicts.
6. Run the bootstrap checks in the Cargo reference. Confine build output to the approved temporary directory, remove that directory after the checks, and report each result or reason for skipping. The `review` flow remains read-only.

Completion: only approved deliverables and separately approved edits remain, existing build output is unchanged, and no temporary output remains. Cargo metadata should confirm one package with both targets and no external dependencies; report any verification that could not be completed.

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
- Schema changes, migration tooling, or schema rollout: [Migrations](references/migrations.md). During `review`, inspect existing evidence without connecting to a database or running migrations.
- HTTP routes, middleware, request lifecycle, or response handling: [HTTP](references/http.md).
- Authentication, authorization, untrusted input, or public endpoints: [Security](references/security.md).
- Remote dependencies, retries, workers, shutdown, or resource limits: [Reliability](references/reliability.md).
- New HTTP entry points, or changes to logging, tracing, completion points, or outcome handling: [Logging](references/logging.md).

These references are bundled with the skill. Do not depend on paths in the source repository or on the skill being installed after the session.
