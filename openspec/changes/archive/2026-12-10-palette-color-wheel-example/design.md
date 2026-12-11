# Design

## Context

See proposal.md. `go65` flushes on BRK then resumes; it only fills `$27` on RDKEY pause via blocking `Fill`. `keyboard.Source.Read` waits on the window channel. SETPAL `$FFDE` already dirties palette RAM so Flush will paint. CLS with `$26=$00` fills glyphs and color RAM with slot 0.

## Goals / Non-Goals

**Goals:**

- Solid-color page that changes only by rewriting palette slot 0.
- A key ready on any BRK frame sets `$27` and the example RTS.
- Tests can inject a queued window key without blocking.

**Non-Goals:**

- HSV math in 6502; use a static RGB table.
- Restoring the default palette on exit.
- Non-blocking stdin when no window (Ctrl+C / process kill).
- Changing RDKEY or blocking `Fill`.

## Decisions

1. **Fill once, SETPAL forever.** Packed `$00` on every cell means fg and bg share slot 0. Walking that slot’s RGBA recolors the whole window without rewriting 1920 cells. **Alternative:** CHROUT a new color each frame — slower and fights CLS.

2. **BRK is the frame and the key poll.** After SETPAL, BRK so Flush runs, then `TryFill`. The example `LDA $27` / `BNE` / loop. **Alternative:** JSR RDKEY between hues — blocks, so the wheel never animates. **Alternative:** YIELD — extra kernal surface for the same host hook.

3. **`TryFill` / `TryRead`, not `Fill`.** Window: `select` on the key chan with `default`. No key → return false, leave `$27`. Ctrl+C still closes the chan / returns false so `go65` exits. Blocking `Fill` stays for RDKEY. **Alternative:** `SetReadDeadline` on stdin — skip unless a window source exists; pipes in tests would hang if `ReadByte` ran on BRK.

4. **Wheel table in the example.** About two dozen RGBA rows, six ramps (R→Y→G→C→B→M→R), A=`$FF`, wrap. Host clock already paces BRK.

## Risks / Trade-offs

- [Headless TTY has no non-blocking peek] → Wheel runs until the process is killed; graphical runs use the window.
- [Slot 0 is also “black” for other software] → Only this process’s `$E000` changes; exit drops the machine.
- [TryFill on every BRK in hello/scroll] → No-op when `$27` is unused; those programs still RTS after RDKEY.

## Migration Plan

Ship example + TryFill + BRK peek together. Rollback is revert. No firmware change.
