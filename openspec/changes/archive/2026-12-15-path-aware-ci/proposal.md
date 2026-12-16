# Proposal

## Why

Every pull request runs all three CI jobs, and the unit and Godog jobs each build cc65 (3 to 5 minutes), even for a Markdown-only change. ADR 0080 already made the local commit gates follow the changed files; CI should follow the same rule. This is backlog item 7.

## What Changes

- Add a `changes` job to `.github/workflows/pull-request-checks.yml` that lists the files changed by the pull request and runs `scripts/gates.sh --classify` on them. It outputs which of `test`, `lint`, `bdd` apply.
- `go-unit-tests`, `go-lint`, and `godog` get a job-level `if` on those outputs. A skipped job reports success.
- Conservative default: a push to `main`, a change to the workflow or `scripts/`, an unrecognized file, or a failure to read the changed-file list runs all three jobs.
- Record the rule and the default in a new ADR (0081), with one example pull request of each kind: docs-only, Go-only, workflow change.
- Update the spec for pull-request checks; the CI rule is the same table the local gates use, so there is one source of truth.

## Capabilities

### New Capabilities

### Modified Capabilities
- `pull-request-checks`: the "runs four checks" requirement becomes "runs the checks the changed files can affect", and a skipped check must not block.

## Impact

- `.github/workflows/pull-request-checks.yml`, `scripts/gates.sh` (maybe a `--files` helper), `scripts/gates_test.go`.
- `docs/adr/0081-path-aware-ci.md`, `docs/adr/README.md`, `AGENTS.md` ADR list, `docs/backlog.md` (remove item 7).
- No Go package code changes.
