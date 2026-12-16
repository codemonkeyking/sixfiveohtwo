# Design

## Context

ADR 0080 put the file-to-gate table in `scripts/gates.sh` (`--classify` reads names on stdin, prints gates; `scripts/gates_test.go` pins it). The workflow has three independent jobs; `go-unit-tests` also runs `make functional`. This repo has no ruleset, so skipped jobs cannot block merging, but they should still read as success if one is added later.

## Goals / Non-Goals

**Goals:** skip jobs the changed files cannot affect; one table for hooks and CI; fail toward running everything.

**Non-Goals:** per-package test selection, caching changes, a ruleset.

## Decisions

- **Reuse `scripts/gates.sh --classify`.** CI and the hook cannot drift. Alternative: `paths-ignore` or a path-filter action. Rejected: `paths-ignore` skips the whole workflow (checks stay "pending" if required) and cannot express the three-way table; an action adds a dependency.
- **A `changes` job gates the others** with `needs: changes` and `if: needs.changes.outputs.test == 'true'` (etc.). A job skipped by `if` reports success.
- **Listing files:** check out with `fetch-depth: 0`, run `git diff --name-only --no-renames origin/$BASE...HEAD` against the pull request's merge base. `push` events skip the diff and output all three. If the diff command fails, the step sets all three to true (`|| echo all`).
- **Gate names map to jobs:** `test` -> `go-unit-tests`, `lint` -> `go-lint`, `bdd` -> `godog`. The classifier prints a space-separated list, and the step turns it into three outputs.
- **Workflow and `scripts/` changes** fall in the classifier's `*)` branch, so they run all three. Add an explicit `scripts/*` and `.github/*` rule plus tests so that is pinned, not accidental.
- **ADR 0081** records the rule; example PRs (docs-only, Go-only, workflow) are opened as draft PRs and linked in the ADR.

## Risks / Trade-offs

- A new top-level directory that holds code runs everything until added to the table (safe direction).
- A docs change that a test reads would be missed; none does today (see ADR 0080).
- The `changes` job adds roughly 10 seconds to every run.
- Opening three example PRs is outward-facing; ask before doing it.
