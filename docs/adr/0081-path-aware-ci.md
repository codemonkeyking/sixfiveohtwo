# 81. Pull request checks follow the changed files

Date: 2026-12-16

## Status

Accepted; its table superseded by ADR 0142

## Context

Every pull request ran all three CI jobs, and the unit and Godog jobs each build cc65 (3 to 5 minutes), even for a Markdown-only change. [ADR 0080](0080-path-aware-local-gates.md) already chose local gates from the staged files with `scripts/gates.sh`.

## Decision

A `changes` job in `.github/workflows/pull-request-checks.yml` lists the files of the pull request (`git diff base...head`) and pipes them to `scripts/gates.sh --classify`. Its outputs `test`, `lint`, and `bdd` gate `go-unit-tests`, `go-lint`, and `godog` with a job-level `if`. A job skipped by `if` reports success, so a ruleset could require these checks without blocking a docs-only pull request.

The default is to run everything. All three jobs run for a push to `main`, a change to `.github/`, `scripts/`, or `.husky/`, any file the table does not recognize, an empty file list, and a failed diff or classifier. The CI and the hook share one table, so they cannot drift; `scripts/gates_test.go` pins it.

Rejected: `paths-ignore` on the trigger, which skips the whole workflow and cannot express the three-way table, and a third-party path-filter action, which adds a dependency.

Example pull requests:

- Docs-only: [#72](https://github.com/codemonkeyking/sixfiveohtwo/pull/72) skipped all three jobs.
- Go-only: [#73](https://github.com/codemonkeyking/sixfiveohtwo/pull/73), a change under `internal/`, runs all three.
- Workflow change: [#71](https://github.com/codemonkeyking/sixfiveohtwo/pull/71), this change itself, ran all three.

## Consequences

- A docs-only pull request finishes in seconds.
- A new top-level directory that holds code runs everything until the table learns it.
- The `changes` job adds about ten seconds to every other run.
