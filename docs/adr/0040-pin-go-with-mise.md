# 40. Pin Go with mise

Date: 2026-12-09

## Status

Superseded by ADR 0042

## Context

ADR 0001 pins Node and npm in `mise.toml`. The simulator is gaining a Go host (`go65`) that must share the same visible, installable toolchain. Contributors should not pick a local Go version.

## Decision

Pin in `mise.toml`:

- Go `1.27.5`
- `golangci-lint` `2.6.1`

Change either version only by editing `mise.toml` and adding an ADR. Go unit tests enforce a 90% statement coverage floor (via `-covermode=atomic`) on `internal/cpu`, `internal/computer`, `internal/assemble`, and `cmd/go65`. Go does not report Node-style branch coverage; tests still cover both sides of flag, wrap, and error branches.

## Consequences

- `mise install` produces Node, npm, Go, and golangci-lint together.
- `cmd/go65` is the Go launch; Node `index.js` remains until a later change removes it.
- A newer Go release does not become the project version until an ADR accepts it.
