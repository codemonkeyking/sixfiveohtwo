# Proposal

## Why

Wiping Node removed the Gherkin features and Cucumber steps that named processor and hex-monitor behaviors. Unit tests remain, but those scenarios are no longer executable. Restore them with Cucumber on Go so the same `.feature` files run without Node.

## What Changes

- Restore the seven Gherkin files from the Node tree (`features/*.feature`) with the same scenario text.
- Add [godog](https://github.com/cucumber/godog) (`github.com/cucumber/godog`) as the Cucumber runner. Step definitions live in Go and call `internal/cpu` and a firmware-owned monitor session. Do not bring back `handleLine` or JavaScript.
- Add `make bdd`. Include it in `make check`, pre-commit, and pull-request checks.
- Record the runner in ADR 0043. Keep ADR 0042 (Go-only host); this adds Godog, not Node Cucumber.

## Capabilities

### New Capabilities

- `godog-bdd`: Executable Gherkin under `features/` runs through Godog against the Go processor and resident monitor.

### Modified Capabilities

- `pull-request-checks`: A pull request must also run Godog; local `make bdd` matches that check.
- `project-readme`: README names `make bdd` and that features live under `features/`.

## Impact

- New module dependency: `github.com/cucumber/godog` (pin in `go.mod`; reason in ADR 0043).
- New `features/` tests; Makefile, Husky, CI, README, `AGENTS.md`, ADR index.
- Processor public API unchanged. Monitor scenarios type into the resident ROM instead of a host command parser.
