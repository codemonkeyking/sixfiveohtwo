# Design

## Context

See proposal.md. Node Cucumber used `handleLine` on a bare `createCpu`. Go has no host command parser: `monitor.Start` types through RDKEY and services YIELD. `//go:embed` and `cpu.New` / `computer.New` stay as they are. Godog v0.16.0 is the Cucumber runner for Go.

## Goals / Non-Goals

**Goals:**
- Same Gherkin text as `HEAD` `features/*.feature`.
- Steps call `internal/cpu` for execute-bytes scenarios.
- Monitor/GO/save/load/assemble/D scenarios type into the resident monitor.
- `make bdd` is `go test` + Godog.

**Non-Goals:**
- Reintroducing `handleLine` or a JS host parser.
- Porting every OpenSpec scenario into Gherkin.
- Counting `features/` toward the 90% statement floor.

## Decisions

1. **Godog via `go test`, not a separate CLI.** `features/godog_test.go` runs `godog.TestSuite` with `TestingT` and `Paths: []string{"."}` (package dir). **Alternative:** `godog` binary. Rejected: CI already uses `go test`.

2. **Pin `github.com/cucumber/godog` v0.16.0** in `go.mod`. Standard library cannot parse Gherkin. ADR 0043 records that (AGENTS.md: new module dependency).

3. **Two worlds.** Execute-bytes: `cpu.New()`. Monitor: `computer.New()` then a key-fed copy of the `Start` pump (YIELD 1–6). Extract a shared loop from `monitor.Start` (e.g. feed a `[]byte` queue until RDKEY with no keys left) so tests do not open a TTY. **Alternative:** `io.Pipe` into `Start`. Rejected: assemble-continue needs a live machine across steps without races.

4. **Restore feature files from git.** Keep scenario names and step wording. Map `the monitor reports {string}` to COUT containing that firmware text (`BRK stopped execution`, `unimplemented opcode $02`). `the monitor reports an error` means COUT shows the invalid-command message.

5. **Save/load** still expand the Gherkin filename to a temp dir, then type `S …` / `L …` with that path, same as the old steps.

6. **Make / CI.** `make bdd` runs `go test ./features`. `make check` and Husky run `bdd` after `test` and `lint`. A third PR job runs `make bdd`.

## Risks / Trade-offs

- [COUT timing / extra `*` prompts] → Assert with `strings.Contains` or trim to the last dump/error block, matching the old exact strings where the ROM still prints them.
- [Godog + golangci typecheck] → Same skip as today if export-data version mismatches.
- [Session helper drifts from `Start`] → One pump function used by both.

## Migration Plan

Restore `features/*.feature`, add Godog steps, then `make bdd`. Rollback: delete `features/` Go files and drop the module require; Gherkin can stay unused.

## Open Questions

None.
