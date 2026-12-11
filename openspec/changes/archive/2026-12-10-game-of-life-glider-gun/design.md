# Design

## Context

See proposal.md. Glyphs `$0400`–`$0B7F` and colors `$D800`–`$DF7F` are 80×24 with matching indices. `go65` already peeks `$27` on BRK (`examples/wheel.asm`). Programs load at `$0C00`. Bitmap RAM `$2000`–`$3F3F` is unused in text mode.

## Goals / Non-Goals

**Goals:**

- One 6502 file that seeds a Gosper gun, steps B3/S23, paints `O`/space, and maps consecutive live age to fg 1–15.
- Frame via BRK; any key RTS.

**Non-Goals:**

- Kernal or go65 changes.
- Toroidal wrap, hashing, or a host Life engine.
- Restoring the default palette on exit.

## Decisions

1. **Glyph plane is live/dead; color high nibble is health.** Live = `'O'`, dead = `$20`. Next generation is computed into scratch at `$2000` (glyphs) and `$2800` (packed colors), then copied onto the planes so neighbors always see the previous generation. **Alternative:** in-place update — wrong neighbors. **Alternative:** CHROUT 1920 cells — too slow for a full page.

2. **Edges are dead.** Neighbor X/Y outside 0–79 / 0–23 do not wrap. Gliders leave the gun instead of colliding from the left. **Alternative:** wrap — the gun eats itself on 80×24.

3. **Health is consecutive live generations.** If a cell was live and stays live, fg = min(old_fg+1, 15). Birth → fg 1. Death → packed `$00`. Palette slots 1–15 are a dim-green to bright-yellow ramp SETPAL’d once at start; slot 0 stays black. **Alternative:** neighbor count as health — flickers every step and ignores longevity.

4. **Gosper gun as a coordinate table.** Classic 36×9 pattern, placed near column 1 and row 5 so the 9-row gun has margin and gliders fly right. Encode as pairs of bytes (col, row), `$FF` terminator. **Alternative:** a 1920-byte bitmap — larger and harder to audit.

5. **`$26=$00`, CLS, then SETPAL 1–15.** Same BRK/`LDA $27` loop as the wheel. Direct `STA` to the planes after CLS; no PLOT.

## Risks / Trade-offs

- [1920×8 neighbor scans are slow at 1 MHz] → Scratch buffers and tight ZP pointers; host clock already paces BRK. Accept a low frame rate.
- [Gun plus gliders fill the right half over time] → Dead edges; that is the demo.
- [Health caps at 15] → Still a visible ramp; the gun’s still cells sit at 15.

## Migration Plan

Add `examples/life.asm` and docs. Rollback is delete those names. No firmware change.
