# 80. Local commit gates follow the staged files

Date: 2026-12-16

## Status

Accepted; its table superseded by ADR 0142

## Context

The pre-commit hook ran `make test`, `make lint`, and `make bdd` on every commit, 3 to 5 minutes each time, even for a change to a Markdown file that none of them read. That cost time and made a docs-only commit look as risky as a CPU change.

## Decision

`.husky/pre-commit` calls `scripts/gates.sh`, which reads the staged file names and runs only the gates they can affect:

- Only `docs/`, `openspec/`, `.agents/`, `.claude/`, `README.md`, or `AGENTS.md`: no gate.
- Any Go file, `go.mod`, `go.sum`, `.golangci.yml`, `mise.toml`, `Makefile`, `cmd/`, or `internal/`: `test`, `lint`, and `bdd`.
- Only `rom/`, `include/`, `examples/`, `lib/`, `features/`, or `tools/`: `test` and `bdd` (the 6502 and C sources are read by the tests and the features; golangci-lint does not read them).
- Anything else, an empty change list, or a change to the gates or the hook: all three.

`GATES=all git commit` runs every gate. `scripts/gates_test.go` pins the table. A file the script has not heard of runs everything, so a new directory is safe until someone adds a rule for it.

CI is not changed here: the pull-request workflow still runs all its jobs (backlog item 7).

## Consequences

- A docs-only commit is instant. A Go commit costs what it did.
- A new top-level directory that holds code must be added to the table, or its commits run all gates, which is the safe direction.
- The hook can no longer be relied on to catch a docs change that breaks a test that reads docs. None does today (`internal/assemble/names_test.go` reads `examples/` and `include/`, which are in the table).
