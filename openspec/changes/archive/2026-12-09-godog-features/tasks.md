# Tasks

## 1. Module and Gherkin

- [x] 1.1 Add `github.com/cucumber/godog` v0.16.0 to `go.mod`. Verify `go list -m github.com/cucumber/godog` prints that version.
- [x] 1.2 Restore the seven `features/*.feature` files from git with the same scenario text (no `step_definitions/*.js`). Verify those files exist and contain `Feature:`.

## 2. Monitor pump and steps

- [x] 2.1 Extract a TTY-free key queue pump from `monitor.Start` so a test can type bytes until RDKEY with no keys left, including YIELD 1–6. Verify existing `internal/monitor` tests still pass (`go test ./internal/monitor`).
- [x] 2.2 Add `features/godog_test.go` with `TestFeatures` and steps: reset `cpu.New` + `ExecuteBytes` for hex-byte scenarios; `computer.New` + the pump for monitor/GO/save/load. Verify `go test ./features` runs the zero-page scenario.
- [x] 2.3 Wire remaining Gherkin steps (poke, registers, cycles, COUT, errors, temp-dir save/load). Verify `go test ./features` passes every restored scenario.

## 3. Make, CI, docs

- [x] 3.1 Add `make bdd` (`go test ./features`), include it in `make check` and `.husky/pre-commit`, add a PR job `make bdd`. Verify `make bdd` and `make help` name `bdd`.
- [x] 3.2 Write ADR 0043 (Godog; module pin; no `handleLine`). List it in `docs/adr/README.md` and `AGENTS.md`. Name `make bdd` and `features/` in the README. Verify those files mention Godog or `make bdd`.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd`. Verify all three exit 0.

## Workflow follow-up

- Archive `godog-features` after review.
- `assemble-go` is already complete and can be archived separately.
