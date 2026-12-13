# Design

## Context

`rom/editor.asm` runs at `$E400`. Its image now ends at `$ECEE`, which leaves 786 bytes below the monitor at `$F000` (`rom/firmware_test.go` enforces the limit). Normal-mode keys are dispatched through the `nkeys`/`nlo`/`nhi` tables. `MODE` is 0 for normal and nonzero for insert. `ins_key` handles every non-normal key, and the status row prints `-- INSERT --` whenever `MODE` is nonzero. `LINE` and `TOPL` are the cursor line and the top line of the view. `redraw` scrolls only when the cursor leaves rows 0–22. Key bytes come from `window.KeyByte` and the `SetOnTypedRune` handler, which drops runes outside printable ASCII, and from `monitor.TranslateKeys`/`readKey`, which fold only `ESC [ A-D`.

## Goals / Non-Goals

**Goals:** fit everything in the remaining ROM, reuse the existing gap primitives (`left1`, `right1`, `peekn`, `insa`, `downs`, `ups`, `to_start`), and keep key bytes 7-bit.

**Non-Goals:** `Ctrl-D`/`Ctrl-U`, undo, counts after an operator (`y3y`), the `e`/`W`/`B` motions, and restoring overwritten text on Backspace in replace mode.

## Decisions

- **Modes.** `MODE` 1 means insert and `MODE` 2 means replace, and both go through `ins_key`. `ik_ch` branches on `MODE`: in replace mode it calls `deln` when `peekn` is not LF or the end of the buffer, then `insa`. This works because overwriting is a delete followed by an insert, so the buffer-full check stays in one place. The status row picks `s_insert` or `s_replace` from `MODE`. The Insert key (`$0F`) runs `EOR #3` on `MODE` in `ins_key` and calls `k_ins` from `nkeys`.
- **Paging.** `Ctrl-F` adds 21 to `TOPL`, clamped so `TOPL` does not pass the last line. It then moves the cursor with `to_start` plus `downs` to `TOPL`, or to the last line when `downs` reports the end. `Ctrl-B` subtracts 21, flooring at line 1, then moves the cursor to `TOPL + 22` with `ups`/`downs`, clamped to the last line. Because the cursor lands inside the new view, `redraw` keeps the `TOPL` that was set. *Alternative:* moving the cursor and letting `redraw` scroll gives a different top row from vim and needs no less code.
- **`Ctrl-U` is out.** `$15` is already the Right arrow (an Apple II convention, ADR 0059), and remapping Right would ripple through the window, the terminal, and the tests. `Ctrl-N`/`Ctrl-P`/`Ctrl-H` already match Down/Up/Left by accident and stay.
- **`:$`.** `cm_exec` checks for a single `$` before the number parse and jumps to `k_bigg`.
- **Word classes.** A small `wclass` routine returns 0 for blank or LF, 1 for `[A-Za-z0-9_]`, and 2 for anything else. `w` skips the current class, then skips blanks and LFs, calling `incline` on each LF. `b` steps left over blanks and LFs, calling `decline`, then over one class run. The motions keep `SCOL` in step through the existing column helpers.
- **`r`.** It reuses the `PEND` path: `r` sets `PEND = 'r'`, and the next key replaces the character with `deln` + `insa` + `left1`. This is a separate branch in `norm_key`, because the other pending keys must match the first key (`dd`, `yy`, `gg`).
- **Host keys.** `KeyByte` adds `KeyPageDown → $06`, `KeyPageUp → $02`, and `KeyInsert → $0F`. Two `desktop.CustomShortcut`s (`Ctrl+F`, `Ctrl+B`) enqueue `$06`/`$02`, next to the existing `Ctrl+C`. `TranslateKeys` and `readKey` also accept `ESC [ 2|5|6 ~` when all four bytes arrived together. `readKey` peeks 3 bytes for this case.
- **ADR 0060** records the new key bytes and replace mode. ADR 0059 stays Accepted, and ADR 0060 extends its key list.
- **Register kinds.** `YSET` is 0 when empty, 1 for lines, and 2 for characters. Register lines are joined by LF with no trailing LF. Linewise `p`/`P` insert the register and then step left `YLEN` bytes, so the cursor lands at the start of the put text without recounting lines. A character yank that copies nothing empties the register, so `p` never moves the cursor for nothing.
- **Counts.** `CNT` (16-bit zero page) collects digits through a shared `mul10` routine, which also replaces the inline multiply in `:N`. The repeatable keys come first in `nkeys` (`NREP` entries): `norm_key` calls their handler `CNT` times, capped at 255. Line and word counts (`yy`, `Y`, `dd`, `yw`) read `CNT` themselves. `G` and `gg` use `goto_line` when a count is set. The count survives a pending first key (`3d` then `d`) and is cleared after any other key and when `:` opens.
- **COUT, not CHROUT.** `$FDED` jumps to a new `cout` in the gap below `$FD0C`. It handles `$0D` (column 0 of the next row, scrolling on row 23) and `$08` (back one cell, to column 79 of the row above at column 0), and sends everything else to `chrout`. CHROUT at `$FFD2` keeps its glyph contract. The terminal trace already treated COUT `$0D` as a newline, so the window and the terminal now agree. *Alternative:* handling CR in the monitor's COUT wrapper would skip the `$FDED` call that the terminal trace relies on. The fix is in ADR 0061.
- **`A` and `RUN` parse.** `A` is recognized only when a space follows (the same rule as `E`, `L`, and `D`), so a bare `A` still examines `$000A`. `RUN` is matched as a word before `R`. Both put the path after the command in the `$0200` line and yield.
- **Host requests.** Request 11 assembles the path with `assemble.AssembleFile`, which resolves `.include` from the file's folder and restores memory on error. It rejects a result that changed `$E400`–`$FFFF` and restores memory. On success it stores the origin at `$29`/`$2A` and an ok flag; on failure it prints the error on one line. Request 12 runs from the origin. These requests continue the 7–10 series and leave `$28` = 1–6 as they are.
- **RUN runner.** Request 12 runs the program the way `runHosted` does in `cmd/go65`: `computer.RunHosted` with a ReadKey that waits on the session's keys, painting through `Screen` before each key wait, and stopping on RTS, BRK, an unknown opcode, or Ctrl+C (ADR 0035). `Host` gets an optional `Pace func(cycles uint64)` that `cmd/go65` sets to the clock sync and a display flush. Tests and `Attach` leave it nil and run at full speed. On return, the host calls kernal TEXT (`$FFC0`) when the video mode is not text, and records the stopped registers as GO does. `G` keeps its current runner. *Alternative:* RUN as A followed by G would not paint, pace, or serve RDKEY, so `hello.asm` would sit at its RDKEY until the GO limit.

## Risks / Trade-offs

- [ROM budget overrun] → Measure after each family lands. If the image gets tight, drop `H`/`L` first, then fold the `w`/`b` class test into one routine.
- [`readKey` turning a lone ESC plus typed `[5~` into PageUp] → Fold only when all bytes are already buffered, the same rule the arrows use.
- [Backspace in replace mode does not restore the old text, unlike vim] → Documented in the spec. Restoring would need a per-session save buffer.
- [Fyne may deliver Ctrl+F as a typed rune too] → The rune handler already drops bytes below `$20`, and the shortcut is the only path.
- [A program that sent `$0D` or `$08` through `$FDED` to draw a glyph now moves the cursor instead] → None of the examples do. CHROUT still draws them.
- [The Delete key acts as Backspace in the editor, not as vi's forward delete] → Accepted for now. A forward-delete byte can be added later.
- [A RUN program can leave graphics mode or a dirty page] → Switch back to TEXT on return. The text page is left as the program drew it.
- [Assembling over the firmware would break the session] → The `$E400`–`$FFFF` guard restores memory and reports the address.
