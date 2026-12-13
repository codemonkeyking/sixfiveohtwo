# Design

## Context

`get_line` in `rom/monitor.asm` loops on `JSR RDKEY`. In the window session the host pump pauses at `RDKEY` (`$FD0C`) until a key comes, and paints the screen at that pause, so whatever color RAM holds at that moment is what the user sees. Color RAM is `$D800 + row*80 + col`. The monitor sets `PACKCOL` to `$70`. Cells ahead of the input are often blank with color `$00` (after CLS or scroll).

## Goals / Non-Goals

**Goals:** a visible cursor at the next input cell in the window, drawn and cleared by firmware, with no host or kernal change.

**Non-Goals:** blinking; a cursor for user programs that call `RDKEY`; a cursor in the terminal session; changing the editor's cursor.

## Decisions

- **Draw in a `rdkey_cur` wrapper that `get_line` calls in place of `RDKEY`.** It computes the color address of (`CURCOL`, `CURROW`), saves its byte, stores `PACKCOL` with nibbles swapped, does `JSR RDKEY` (so the host still pauses at `$FD0C`), stores the saved byte back, and returns the key. This keeps `RDKEY` a plain latch read and leaves GO/RUN programs untouched. Alternative, a cursor in the kernal `RDKEY` or the host painter, was rejected: it would change every program's screen and move monitor behavior out of `rom/monitor.asm`.
- **Swap `PACKCOL`, not the cell's own color.** Swapping the cell's byte would leave a blank `$00` cell at `$00`, so the cursor would be invisible. Using `PACKCOL` swapped (`$07` for `$70`) matches the editor's `hilite` look and always shows.
- **Steady block, no blink.** The machine is paused at `RDKEY` while it waits, so a blink would need host timers. A steady reverse-video cell is enough to show the monitor is waiting.
- **Row 24 after wrap.** CHROUT can leave `CURROW` at 24 after writing column 79 of row 23; it scrolls on the next write. In that case `get_line` scrolls and sets `CURROW` to 23 first, as CHROUT would, so the cursor is on screen and a later Backspace still lands on the right cell.
- **State.** Two zero-page bytes for the color pointer and one for the saved byte, chosen from slots no monitor, editor, or kernal routine uses across `RDKEY` (the kernal `SCRATCH` `$00-$09` is clobbered by `SCROLL`, so do not keep the pointer there across that call). Record the slots in the header comment of `rom/monitor.asm`.
- **ROM placement.** `$F000–$F7EF` had only 3 free bytes, so `rdkey_cur` lives in a second `* =` segment of `rom/monitor.asm` that ends just below `$F000`, in the free space after the editor image (which ends at `$EFA5`). `get_line` changes `JSR RDKEY` to `JSR rdkey_cur`, adding no bytes to the main segment. A test pins that the editor image ends before this segment and the main segment ends before `$F7F0`, since the assembler does not reject overlapping segments.

No ADR: the runtime, memory model, and CPU API are unchanged.

## Risks / Trade-offs

- [`PACKCOL` with equal nibbles gives an invisible cursor] → only if a user sets it so; the monitor's own `$70` is fine.
- [Saved byte goes stale if something else writes that cell while waiting] → nothing runs while paused at `RDKEY`, so the restore is exact.
- [Editor headroom shrinks to a few bytes below the cursor segment] → the layout test fails as soon as the editor grows into it; move the segment or shrink code then.
