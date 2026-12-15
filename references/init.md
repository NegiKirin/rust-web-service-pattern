# Initialize from the template

## Bundle and requirements

Install the full bundle at `.claude/skills/rust-web-service-pattern/` in the project that uses the skill, or `~/.claude/skills/rust-web-service-pattern/` for personal use. Keep `SKILL.md`, `references/`, `rules/`, `scripts/`, and `template/` together, including the template's dotfiles. Copying requires Node.js 22 or later, but no Node packages or Rust toolchain. The Git CLI detects the worktree root when no target is specified.

Init uses the local bundle, which includes API hardening and a working database migration. It excludes the real `.env`, Git history, and `.git` metadata. Confirm redistribution rights for bundled third-party code before sharing publicly.

## Enable project rules (optional)

To load the [architecture](../rules/rust-web-service/architecture.md), [API design](../rules/rust-web-service/api-design.md), and [linting](../rules/rust-web-service/linting.md) rules automatically in a selected project, copy them by hand from the bundle into `.claude/rules/` under that project's root. Review existing rules before merging or replacing them. The rules load when Claude Code reads, creates, or edits a matching Rust file (`**/*.rs`). Installing the skill bundle alone does not activate them, and the initializer does not install them.

## Preview and apply

Run the script by its absolute path from the caller's working directory. Supply `--name` for both preview and apply. Use a lowercase ASCII name beginning with a letter and containing letters, digits, and single hyphens between segments, up to 64 characters. Reserved names and names that collide with packages in the bundled lockfile are rejected; the script neither normalizes nor infers the name. For `billing-api`, the Cargo package and binary are `billing-api`, and the Rust crate identifier is `billing_api`.

Omit `--target` to select the Git worktree root, or the current directory outside a Git worktree. Pass the name and target as separate quoted arguments. Prefix relative paths that start with `--` with `./`.

```sh
node "$SKILL_DIR/scripts/init_project.mjs" --name billing-api --target './my app'
node "$SKILL_DIR/scripts/init_project.mjs" --name billing-api --target './my app' --overwrite
# Run only after approving the overwrite preview above. Substitute the actual plan ID.
node "$SKILL_DIR/scripts/init_project.mjs" --name billing-api --target './my app' --overwrite --apply PLAN_ID
```

- `CREATE`: the file does not exist. `UNCHANGED`: the bytes match; the file is left alone. `CONFLICT`: the contents differ and block the entire apply operation. `OVERWRITE`: the contents differ and the existing file will be backed up before replacement.
- `--overwrite` alone still runs a preview. Preview renders the project name before comparing files. Apply recalculates `PLAN_ID` using the absolute target, overwrite mode, paths, rendered bytes, and existing file state. Keep the same `--name` in both commands; a different name requires a new preview and approval. If the plan changes, generate and approve a new preview. Keep `--overwrite` in both commands when approving replacements.
- Use a directory you control on a filesystem that supports hard links for new files. Do not edit the target tree or template concurrently. The script rejects symlinks and file type conflicts on paths it uses; it does not scan unrelated files. It does not run Cargo, access the network, install rules, or modify `.git`, `.env`, or `.claude` in the target.

## Backup and verification

When files will be replaced, the script prints `BACKUP` followed by a JSON-encoded path to a temporary directory outside the target. Set `TMPDIR` to a location outside the target if the default is inside it. `BACKUP_COMPLETE` means all files to be replaced were backed up under their relative paths before any target writes. Keep the backup somewhere safe: it contains the project's previous file contents, and the operating system may clean up the temporary directory. The backup preserves file bytes, not the entire tree or all metadata.

`APPLIED` means the operation completed. Run the preview again with the same target; every template file should be `UNCHANGED`. If apply fails, use `WRITING` and `WRITTEN` and compare the target with the preview. The file being written may already have changed, and the tree is not rolled back automatically. To recover, inspect each backed-up file before copying it back to the corresponding path. Review newly created files separately using the `CREATE` list. Do not overwrite newer changes during recovery without checking them.

Before building or running the copied application in a development environment, review its settings against the [operational boundaries](architecture.md#http-contract-and-operational-boundaries). Init does not verify Rust runtime behavior.
