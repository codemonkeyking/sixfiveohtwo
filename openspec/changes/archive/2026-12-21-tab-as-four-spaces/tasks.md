# Tasks

## 1. COUT tab expansion

- [x] 1.1 Add a `$09` branch to COUT in `rom/kernal.asm` after the `$08` check: compute 1–4 from `$24 AND #3 EOR #3 + 1`, push A, loop CHROUT with `$20`, pop A, RTS. Verify the kernal assembles without errors (`make test` compiles it).
- [x] 1.2 Add Go unit tests in `internal/computer` for COUT tab expansion: tab at column 0 (4 spaces), column 1 (3 spaces), column 3 (1 space), and column 79 (wraps to next row). Each test calls `cpu.ExecuteBytes` with a JSR to `$FDED` after setting `$24`/`$25` and checks the glyph cells and final cursor column. Verify with `make test`.
- [x] 1.3 Add a Go unit test that A is preserved after COUT tab (load A with `$09`, JSR `$FDED`, check A is still `$09`). Verify with `make test`.

## 2. Shell line editor tab expansion

- [x] 2.1 Add a `$09` branch to `getline` in `rom/shell.asm` between the `$7F` (delete) check and the `$20` filter: compute 1–4 spaces from `SHLEN AND #3 EOR #3 + 1`, check SHLEN + count ≤ 254, store `$20` bytes into LINE and echo via `out`, bump SHLEN. Verify the shell assembles without errors (`make test`).
- [x] 2.2 Add a Godog scenario in `features/` for tab in the shell line editor: the operator presses Tab at the start of a line, then types `echo hi`, and the command line the shell parses begins with 4 spaces. Verify with `make bdd`.

## 3. Integration and gates

- [x] 3.1 Run `make test`, `make lint`, and `make bdd`. All gates pass with the new code and tests. Verify no regressions.

## Workflow follow-up

- Archive the change after review and merge.
