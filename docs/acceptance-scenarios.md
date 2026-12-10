# Acceptance scenarios

These scenarios are practical checks for the skill itself. The seam is one manually invoked skill call with the documented path-first order `/rust-web-service-pattern <absolute-path> <flow>`. Observe the displayed resolved path, exact proposed file list, approval boundary, filesystem state, and Cargo checks. Do not assert tool-call order, exact wording, or reference-file internals.

## Scenario A: empty temporary repository

Given a new empty temporary Git repository, invoke `/rust-web-service-pattern <absolute-path> bootstrap`. Assert that the response displays the canonical absolute path and exact proposed list and that no files appear before approval. Approve exactly that path and list. Verify the result against the [bootstrap file inventory](../references/cargo-bootstrap.md#proposed-bootstrap-file-list): one Edition 2024 package with binary and library targets, a Cargo-generated lockfile, declared starter modules, `migrations/README.md`, `tests/README.md`, and `target/` ignored. Assert that `migrations/` contains only its README and that there are no external dependencies, HTTP server, DB implementation, migration tooling, sample features, or `.claude/rules/` files. Check that `docs/architecture.md` covers module ownership, dependency direction, SQL placement, dependency defaults, and tests by boundary without relying on the source repository. Run the Cargo scaffold checks with separately approved scratch space as needed; record those checks separately from actual skill invocation.

## Scenario B: compatible and conflicting files

Given a temporary repository containing compatible guidance or an effective ignore rule for `target/`, invoke bootstrap and approve only new files. Assert existing files retain their content and no duplicate ignore rule is added. When an existing `.gitignore` leaves `target/` unignored, assert the skill proposes a separate diff. Decline it and verify the file remains unchanged and the skill reports that `target/` is unignored; approve it separately in another run and verify the agreed diff and effective ignore rule. For conflicting guidance, assert the file remains unchanged until its separate diff is approved.

For an approved build check, verify that artifacts stay in the approved temporary directory, the directory is removed even if a check fails, and any pre-existing `target/` remains unchanged. Without temporary-directory approval, assert that build checks are skipped and reported.

## Scenario C: existing Cargo repository

Invoke bootstrap against each of these targets: an existing package, a virtual workspace root, and a directory without its own manifest inside an existing workspace. Assert that bootstrap explains why it stopped and writes nothing. Compare the target and enclosing project before and after, including their manifests, lockfiles, and workspace membership. Do not expect a diff proposal for an existing manifest.

For the existing package, invoke `review` and assert the filesystem is unchanged, Cargo actions are read-only, and findings cite evidence. Test ordinary coding requests separately in Scenario E.

## Scenario D: logging guidance

For a new HTTP entry point, or a change to its logging, tracing, or outcome handling, apply the [logging acceptance tests](../references/logging.md#acceptance-tests). Check that tests cover early rejection and final retry outcomes where applicable, parse the serialized JSON Lines, check secret sentinels in nested errors and configured fallback, and verify correlation isolation under concurrency. For a configured buffer or exporter, verify the selected overflow, failure, and shutdown behavior. Record document inspection, application test results, and actual skill invocation separately; none substitutes for another.

## Scenario E: bundle and rule discovery

- **Bundle:** From a clean checkout of the candidate revision, parse `SKILL.md` frontmatter and verify that every file listed in its References section and all four separate rule templates exist. In a disposable skill installation without the rule templates, verify Scenario A still succeeds.
- **Separate rule installation:** For the rule-discovery fixture, copy the four templates into `.claude/rules/rust-web-service/` separately from bootstrap. Compare each installed rule with its source template. This establishes file installation only.
- **Discovery:** Start a fresh Claude Code session rooted at the target without invoking the skill. Verify through the session's loaded instruction view (for example, `/memory`) that all four target-local rules were loaded. Record the paths so personal rules do not count as evidence.
- **Behavior without skill invocation:** In that session, use a prepared service fixture with an existing completion observer. Ask for a small change to a protected HTTP mutation without naming the skill, mentioning logging, or prescribing the implementation. Inspect the diff and tests: the handler calls the use case rather than the DB or repository; the use case enforces authorization; denied writes leave state unchanged; success and rejection each produce one redacted completion event; and Cargo dependencies are unchanged. Record observed behavior separately from discovery; neither proves enforcement.

## Scenario F: production changes

**Ordinary coding request:** In a fixture with the rules installed separately, request a protected HTTP mutation with dependent DB writes and a remote call without invoking the skill. Inspect the diff and tests for atomic writes, authorization, a bounded remote call, and one redacted HTTP completion event. For a pure domain change, verify the result stays scoped to the business behavior and its tests.

**Skill behavior:** In `review`, use a prepared diff missing those guarantees and verify the findings identify the omissions with evidence and leave the filesystem unchanged. For bootstrap, verify Scenario A's package and starter module inventory without production dependencies or installed rules.

**Application checks:** Run only the checks for affected behavior. These are not evidence of skill invocation or rule discovery.

| Boundary | Evidence |
| --- | --- |
| Transaction | A successful operation commits all writes. Intermediate and final write failures roll back prior changes. A commit failure never reports success. Concurrent requests preserve the invariant. |
| HTTP | One completion event for success, malformed input, middleware rejection, and dependency failure. Multiple observations of the same failure produce one event. Exercise timeout or disconnect without fabricated status and body errors according to the chosen completion point. |
| Security | Invalid credentials and denied object or tenant access are rejected; denied writes leave state unchanged. Applicable limits and redaction hold. |
| Reliability | Retries fit the deadline and attempt cap; permanent failures are not retried. Ambiguous mutations are not blindly replayed. Applicable deduplication, saturation, readiness, and shutdown behavior match the configured policy. |
| Logging | Parse serialized JSON Lines, verify field names and types against the selected schema, and test optional fields and redaction on affected paths. |

## Scenario G: read-only migration review

Prepare a disposable SQLx service fixture with a diff that edits a migration and checked-in deployment evidence showing that the original migration was applied in a shared environment. Invoke `review` on the fixture. Verify that the finding cites the changed SQL and the deployment evidence, recommends a new corrective migration, and does not claim to have checked live database state. Verify that no files change, no database connection is attempted, and no migration or query metadata preparation command runs.

## Reproducible acceptance procedure

1. Create isolated temporary fixtures outside this source repository for Scenarios A–C. Record each canonical path and the initial state of the target and any enclosing Cargo project.
2. Run bootstrap manually. For the empty target, capture the displayed path and exact creation list; assert no changes before approval. Approve any temporary build-output directory separately from the deliverables. For existing files, approve or decline each proposed diff separately. Record observed writes, cleanup, and Cargo check results.
3. For each existing Cargo package or workspace case, assert bootstrap stopped without modifying either the target or its enclosing project. On the existing package, run `review` and verify it leaves the filesystem unchanged.
4. Record static inspection, Cargo scaffold checks, actual skill invocation, rule discovery, and behavior checks separately. Run runtime scenarios only in an authorized session; if an invocation would incur cost, obtain approval first. Mark unavailable runtime checks as not run, not as static passes.
