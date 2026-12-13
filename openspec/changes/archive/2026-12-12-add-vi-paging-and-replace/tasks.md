# Tasks

## 1. Host key bytes

- [x] 1.1 Export `KeyPageDown = 0x06`, `KeyPageUp = 0x02`, and `KeyInsert = 0x0f` in `internal/monitor/editor.go`. Fold `ESC [ 6|5|2 ~` in `TranslateKeys` and in `readKey` (peek 3 bytes, fold only when all are buffered).
- [x] 1.2 Map `KeyPageDown`, `KeyPageUp`, and `KeyInsert` in `window.KeyByte`. Add `Ctrl+F` and `Ctrl+B` shortcuts that enqueue `$06` and `$02`.
- [x] 1.3 Add unit tests in `internal/monitor/editor_test.go` and the window `KeyByte` test for the new sequences and keys, including a lone ESC followed by `[5~` in a later read staying unfolded.

## 2. Editor navigation (`rom/editor.asm`)

- [x] 2.1 Make `:$` in `cm_exec` jump to the last line.
- [x] 2.2 Add the `Ctrl-F` and `Ctrl-B` page handlers that set `TOPL` and the cursor as in design.md. Register them in `nkeys`/`nlo`/`nhi`.
- [x] 2.3 Add `H` and `L`.
- [x] 2.4 Add the `wclass` routine and the `w` and `b` motions, crossing LFs and stopping at the buffer ends.
- [x] 2.5 Add editor tests for paging (forward, back, near the end), `:$`, `H`/`L`, and `w`/`b`, using the spec scenarios.

## 3. Replace mode (`rom/editor.asm`)

- [x] 3.1 Add `R` (sets `MODE` 2), and `-- REPLACE --` in the status row chosen by `MODE`.
- [x] 3.2 In `ins_key`, overwrite in replace mode (`deln` + `insa` unless the cursor is at LF or the end of the buffer), make Backspace move left without deleting, and toggle `MODE` with `EOR #3` on `$0F`. In normal mode, `$0F` acts as `i`.
- [x] 3.3 Add `r<char>` through the `PEND` path, leaving the buffer unchanged on an empty line, on Escape, or on a key that is not printable.
- [x] 3.4 Add editor tests for overwrite, append past the end of the line, the Insert toggle, `r`, and `[+]`.

## 4. Records and integration

- [x] 4.1 Write `docs/adr/0060-vi-paging-and-replace-mode.md`. Add it to `docs/adr/README.md` and to the AGENTS.md record list.
- [x] 4.2 Add Godog scenarios to `features/asm-editor.feature` for page forward, `:$`, replace mode, and `r`.
- [x] 4.3 Confirm `TestEditorFitsBelowMonitor` passes and note the new image end in the ADR. Run `make test`, `make lint`, and `make bdd`.

## 5. Monitor A and RUN

- [x] 5.1 In `internal/monitor`, add request 11 (assemble the path with `assemble.AssembleFile`, guard `$E400`–`$FFFF`, return the origin at `$29`/`$2A` or print the error on one line) and request 12 (run from the origin). Add unit tests.
- [x] 5.2 In `rom/monitor.asm`, parse `A path` (space required) and `RUN path` (before `R`). Reject a missing path as an invalid command, print the origin after `A`, and yield 11 then 12 for `RUN`. Stay below `$F7F0`.
- [x] 5.3 Add the RUN runner: RunHosted with session key waits, `Screen.Paint` before each wait, the Ctrl+C break, TEXT on return, and stopped registers kept as GO keeps them. Add `Host.Pace` and set it in `cmd/go65` to the clock sync and a display flush.
- [x] 5.4 Add tests: `A` assembles with an include and prints the origin, an assembly error leaves memory unchanged, the firmware guard, bare `A` still examines `$000A`, `RUN` returns to `*` after RTS and after a program waiting on RDKEY, and Godog scenarios for `A` and `RUN`.
- [x] 5.5 Write ADR 0062 and index it in `docs/adr/README.md` and AGENTS.md. Add `A` and `RUN` to the README monitor table. Run `make test`, `make lint`, and `make bdd`.

## 6. COUT Return and Backspace, and the Delete key

- [x] 6.1 Route `$FDED` to a kernal `cout` that moves on `$0D` and `$08` and sends other bytes to CHROUT. Note the change in `include/kernal.asm`.
- [x] 6.2 Echo BS, space, BS on a monitor Backspace. Map the window's Delete key and the terminal's `ESC [ 3 ~` to `$7F`.
- [x] 6.3 Add COUT tests in `internal/computer` and window/terminal monitor tests in `internal/monitor`. Write ADR 0061 and index it.

## 7. Yank variants and counts (`rom/editor.asm`)

- [x] 7.1 Add the count: digit parse through a shared `mul10` (also used by `:N`), repeat for the first `NREP` keys, clear after other keys and when `:` opens, and `NG`/`Ngg`.
- [x] 7.2 Add `Y` and counted `yy`/`dd` as multi-line register text. Make linewise `p`/`P` leave the cursor on the first put line.
- [x] 7.3 Add `yw` and `y$` as character yanks, and character `p`/`P`.
- [x] 7.4 Add editor unit tests and Godog scenarios for counts, `Y`, `yw`, `y$`, and character puts. Update the README key table and ADR 0060, check the image still fits below `$F000`, and run `make test`, `make lint`, and `make bdd`.
