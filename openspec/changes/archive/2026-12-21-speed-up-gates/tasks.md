# Tasks

## 1. Baseline measurements

- [x] 1.1 Record wall-clock time for `make test`, `make lint`, and `make bdd` individually (`time make <gate>`). Record per-package times for the 13 test specs and add an `AfterScenario` hook in `features/godog_test.go` that logs elapsed time per scenario. Save results in a scratch file. Verify: the timing data exists and the slowest packages and scenarios are identified.

## 2. Cache assembled ROM in `computer.New()`

- [x] 2.1 Add a `sync.Once` and `romSnapshot [65536]byte` at package level in `internal/computer/computer.go`. The once-func assembles kernal, monitor, shell, and monext into a temporary `cpu.New()` via the existing `kernalSource`/`monitorSource`/`shellSource`/`monExtSource` vars and `assembleMem`, then copies memory into the snapshot. `New()` calls `romOnce.Do(…)`, copies the snapshot into the new CPU, and then applies palette, font, and `attachMapper()` per-instance. Verify: `go test ./internal/computer` passes and existing tests in `internal/computer`, `internal/monitor`, `cmd/go65`, and `features` still pass.
- [x] 2.2 Add a test `TestNewMatchesFreshAssembly` in `internal/computer/computer_test.go` that creates a machine via `New()` and a machine assembled from scratch (calling `assemble.Assemble` on each ROM source directly), then compares ROM bytes (`$D100`–`$FFFF`) are identical. Verify: the test passes.
- [x] 2.3 Confirm `internal/computer/new_error_test.go` still works. If `sync.Once` fires before the test overrides the source vars, add a package-internal `resetROMCache()` helper called from the error tests. Verify: `go test ./internal/computer` passes with `-count=1` (no test cache).

## 3. Parallel unit-test packages in `make test`

- [x] 3.1 Rewrite the `test` target in the Makefile to run the 13 package specs as parallel background jobs. Each job runs `go test <pkg> -coverpkg=<pkg-pattern> -covermode=set -coverprofile=<tmpfile>` and records its exit status. After all jobs finish, check each per-package coverage profile against the 90% floor, then report results. Keep the final `go test ./rom` as before. Verify: `make test` passes, produces the same pass/fail and coverage results as the old sequential version, and runs faster (compare wall time to baseline).

## 5. Run Godog scenarios in parallel

- [x] 5.1 Make `make bdd` run `BDD_JOBS` processes of the features test binary that claim scenarios from a shared directory, and time it against the baseline. Verify: all scenarios pass, a failing scenario fails the target, and `go test ./features` still runs everything.

## 6. ADR and integration

- [x] 6.1 Write ADR 0102 documenting the gate-speed changes: ROM cache in `computer.New()`, parallel test packages, coverage mode, and parallel Godog processes. Follow the existing ADR shape. Update `docs/adr/README.md` index. Verify: the ADR file exists and the README index includes it.
- [x] 6.2 Run `make test`, `make lint`, and `make bdd` end to end. Verify: all three pass. Run `GATES=all git commit --allow-empty -m test` in a throwaway branch to confirm the pre-commit hook runs all three gates successfully, then reset.
