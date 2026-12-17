## 1. Survey

- [x] 1.1 Check primary sources for `A`, `L`, `S` equivalents in the Apple ][+ Monitor, the Woz Monitor and one C64 monitor; note each source URL.

## 2. ROM and host

- [x] 2.1 `rom/monitor.asm`: remove `cmd_a`, `cmd_run`, `cmd_s`, `cmd_l`, their `is_*` matchers, `file_arg`, `run_reset`, `w_run` and the header comments; keep `$F7F0`. Record free bytes before and after.
- [x] 2.2 `internal/monitor`: remove requests 2, 3, 11, 12 and the code only they use (see design).

## 3. Tests

- [x] 3.1 Add tests that `A f`, `RUN f`, `L f` and `S 800.8FF f` are rejected, write nothing, and bare `A` still examines.
- [x] 3.2 Remove or port the tests that use the four commands (`internal/monitor/{monext,run,monitor}_test.go`, `cmd/go65/{main,runhooks}_test.go`, `rom/firmware_test.go` if affected); port shared behavior to shell programs.
- [x] 3.3 Remove the save and load scenarios and steps from `features/hex-monitor.feature` and `features/godog_test.go`; add a rejection scenario.

## 4. Docs

- [x] 4.1 Write ADR 0082 (comparison with sources, what was removed, bytes freed, consumers: none named); update the index, `AGENTS.md` record list, and statuses of 0062, 0010, 0066.
- [x] 4.2 Update `README.md`, `docs/os.md` (the "as under the monitor's `RUN`" line) and remove item 6 from `docs/backlog.md`.
- [x] 4.3 Update deck slides `monitor`, `moninside`, `next`, `glance` (6502 line and ADR counts). Do not republish without asking.

## 5. Checks

- [x] 5.1 Run `make test`, `make lint`, `make bdd`.
