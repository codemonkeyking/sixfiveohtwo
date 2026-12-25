# 42. Go is the only host

Date: 2026-12-09

## Status

Superseded by ADR 0133

## Context

ADR 0040 added a Go host beside Node. The two stacks duplicated the processor, assembler, computer, monitor adapter, and examples. Maintaining both was the cost of a transition that is finished.

## Decision

The simulator is a Go module. `cmd/go65` launches the resident monitor. Opcode families live under `internal/cpu`. There is no Node runtime, `package.json`, JSLint, Cucumber, or JavaScript sources.

`mise.toml` pins Go `1.27.5` and golangci-lint. Pull-request checks are `make test` and `make lint`. Pre-commit runs those Make targets. Commit-msg checks a non-empty subject of at most 120 characters without commitlint.

This supersedes ADR 0001 (Node pin), ADR 0002 (ES modules), ADR 0004 (node:test and Cucumber), ADR 0006 (JSLint pull-request checks), ADR 0007 (npm Husky and Node coverage), ADR 0015 (commitlint), and ADR 0040 (Go beside Node). ADR 0041’s Node `assemble.js` lockstep is superseded; the `GO` directive in `internal/assemble` remains. Those records stay as history.

## Consequences

- `mise install` installs Go and golangci-lint only.
- Tests are `*_test.go` next to packages.
- Firmware remains `rom/*.asm`, assembled by `internal/assemble`.
