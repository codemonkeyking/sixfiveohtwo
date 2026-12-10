# 1. Pin the toolchain with mise

Date: 2026-12-06

## Status

Superseded by ADR 0042

## Context

The simulator is a Node program. Contributors and agents need the same Node and npm versions, and those versions should be visible in the repo rather than assumed from the machine.

## Decision

Pin the tools in `mise.toml`:

- Node `26.14.0`
- npm `12.2.3`

Go and golangci-lint are pinned in ADR 0040.

Change either version only by editing `mise.toml` and adding an ADR.

## Consequences

- `mise install` produces the toolchain the project expects.
- Node 26 is the baseline for language features and for the built-in test runner.
- A newer Node release does not become the project version until an ADR accepts it.
