---
name: rust-web-service-pattern
description: Review a Rust web service or initialize it from the bundled Axum starter.
disable-model-invocation: true
argument-hint: "review [--target PATH] | init --name NAME [--target PATH]"
---

# Rust web service pattern

Parse `$ARGUMENTS` as `review` or `init` plus an optional `--target PATH`; `init` also accepts `--name NAME`. If the mode is missing or unclear, ask which mode to use. Interpret relative paths against the caller's working directory; default to its Git root or, without Git, the working directory. Never infer the target from `${CLAUDE_SKILL_DIR}`. Pass the path as a literal argument, never as shell source.

## `review`

Read [the review procedure](references/review.md), [the architecture rules](rules/rust-web-service/architecture.md), and [the API design rules](rules/rust-web-service/api-design.md). Follow the read-only procedure until the report names the target, the traced flow, ranked findings and unverified checks. Stop without writing to the target or running its code.

## `init`

1. Read [the init procedure](references/init.md). Use the project name explicitly supplied in the request or via `--name`. If it is missing, ask for it and wait before running preview; never infer it from the path or Git remote. Run `node "${CLAUDE_SKILL_DIR}/scripts/init_project.mjs" --name NAME` from the caller's directory with the name and optional target passed as separate quoted arguments. If the name is invalid, ask for a replacement. Finish this step when you have the project name, absolute destination, all file actions and a `PLAN_ID`, or an error that blocks the plan.
2. Show the exact list of files to create or replace and any blockers. For replacements, preview with `--overwrite` only if the user requests it; show all replacements and explain the backup. Wait for explicit approval of this preview. A request to initialize does not approve an unseen list.
3. Apply using `--apply PLAN_ID` with the same name, target and overwrite mode. If the plan changed, show a new preview and ask again. Report completion or partial writes and the backup location if any. After a successful apply, tell the user that the bundled `User` feature is a working example, not a requirement. Recommend removing it if unneeded or adapting it to the project's first real feature while preserving the layer boundaries. Do not remove or adapt the example during init. Do not build or run the target, or install rules into it.
4. For schema changes or rollout, point to [the migrations reference](references/migrations.md). Point developers to [the architecture reference](references/architecture.md) when changing a layer boundary and [the API design reference](references/api-design.md) when defining or changing an HTTP contract. For local lint verification or policy changes, point developers to the [linting reference](references/linting.md). For automatic loading of the Rust rules, point them to [optional project rule installation](references/init.md#enable-project-rules-optional).
