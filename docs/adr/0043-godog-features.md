# 43. Godog runs restored Gherkin features

Date: 2026-12-09

## Status

Superseded by ADR 0141 and ADR 0142

## Context

ADR 0042 removed Node, including `@cucumber/cucumber` and `features/step_definitions/*.js`. The Gherkin scenarios still name processor and hex-monitor behavior. The Go standard library cannot parse Gherkin. Monitor commands now run in resident firmware, so steps must not restore a host `handleLine` parser.

## Decision

Add `github.com/cucumber/godog` v0.16.0. Restore `features/*.feature`. Step definitions live in `features/godog_test.go` and run through `go test` (`make bdd`). Execute-bytes steps call `cpu.New` / `ExecuteBytes`. Monitor steps type through RDKEY on `monitor.Attach` / `Host.Type`. The host does not parse examine, deposit, or GO.

## Consequences

- Pull-request checks and pre-commit run `make bdd` in addition to unit tests and lint.
- A later runner change needs a new ADR.
