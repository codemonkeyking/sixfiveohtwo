# Tasks

## 1. Firmware

- [x] 1.1 In `rom/monitor.asm`, add `MONCOL = $70` and a `run_reset` subroutine: `STA $26` with `MONCOL`, then send CR through `COUT` only when `$24` ≠ 0. Update the header comment.
- [x] 1.2 Call `run_reset` from `cmd_run` after the `$2D = $FF` check and before `JMP go_done`. The failed-assembly path keeps its plain `RTS`.

## 2. Tests

- [x] 2.1 In `internal/monitor/run_test.go`, add a window-page test: the program sets `PACKCOL` `$1E`, prints `HI` with no CR, and RTS. The state line starts at column 0 on the next row, with color bytes `$70`, and `PACKCOL` is `$70`.
- [x] 2.2 Add a test for a program that ends with CR: no blank row before the state line.
- [x] 2.3 Add a test for a program that changes color and then hits an unknown opcode: the report is at column 0 in `$70`. This replaces the BRK version.
- [x] 2.4 Add a test that a failed `RUN` (assembly error) leaves `PACKCOL` unchanged.
- [x] 2.5 Add a test that `StartWindow`'s `PACKCOL` seed equals the immediate `run_reset` loads, so the two values stay in step.
- [x] 2.6 Add a Godog scenario in `features/hex-monitor.feature` (with step glue if needed) for RUN mid-line → state line at column 0 in `$70`.

## 3. Integration

- [x] 3.1 Add one consequence line to ADR 0062 noting that RUN exit restores `PACKCOL` and a fresh line in firmware. If the archive needs it, refresh the hex-monitor spec text.
- [x] 3.2 Run `make test`, `make lint`, and `make bdd`.

## 4. BRK frames and palette (from operator testing)

- [x] 4.1 In `stepRun`, make `brk` a frame break: take a queued key, else poll `tryKey`. Fill `KEYLAT`. Treat Ctrl+C or a closed source as a break. Resume at `PC`. Return when there is no key and the pump must not wait.
- [x] 4.2 Add `WithTryKey`. `Start` polls its key channel. `cmd/go65` passes the window's `TryRead` when the source is a `keyboard.Tryer`.
- [x] 4.3 Snapshot `$E000`–`$E3FF` in `serviceRun` and restore it in `finishRun`.
- [x] 4.4 Tests: replace `TestRunBRKReports` with a BRK frame loop that ends on a key, Ctrl+C at BRK breaks, `tryKey` feeds `KEYLAT`, and SETPAL slot 7 is restored. Add a Godog scenario for the BRK frame.
- [x] 4.5 Update the ADR 0062 note: BRK in RUN continues, and the palette is restored by the host.
- [x] 4.6 Once a RUN program has hit a BRK, skip `Sync` on mid-frame slices so the window does not flash. Test: a framed program syncs once per BRK plus once at return.
