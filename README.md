# Rust web service skill

This repository is the source bundle. Keep `SKILL.md`, `references/`, and `rules/` together.

## Install and invoke

Copy all three entries into `~/.claude/skills/rust-web-service-pattern/` for personal use, or into `.claude/skills/rust-web-service-pattern/` in the project that hosts the skill. Installing the bundle does not configure a target repository.

Invoke `/rust-web-service-pattern <absolute-repo-path> <bootstrap|develop|review>`. `bootstrap` installs the four bundled rules under the approved target's `.claude/rules/`. `develop` changes existing code; `review` is read-only.

Before releasing, check a clean checkout of the intended revision: `SKILL.md` has valid YAML frontmatter, `references/` has all seven references and their local links resolve, and `rules/` has all four templates listed in `references/cargo-bootstrap.md`. Run or record the limitations of the checks in `references/acceptance-scenarios.md`. Local untracked files are not part of a released revision.
