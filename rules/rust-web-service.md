# Rust web service rules

## Development

- Inspect the existing layout before editing. Preserve intentional project decisions and report conflicting instructions before changing the affected area.
- For a feature or fix, identify the observable behavior and write a focused test first. Confirm it fails for the intended reason, make the smallest implementation, then rerun the relevant checks. Keep unrelated edits out of the diff.
- Keep secrets out of source, logs, and client responses.

## Verification

- Run focused tests and the repo's required formatting, lint, and test checks. Review the diff for scope and boundary violations; a passing build does not verify dependency direction.
- Report checks that passed, failed, or were skipped. Give the reason for each skipped check.
