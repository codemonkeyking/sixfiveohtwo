# Design

## Context

See proposal.md Why. Jump stubs sit at `$FFD2`, `$FFD5`, `$FDED`, `$FFE7`, `$FFEA`, `$FFED`. `$FFD8`–`$FFE6` is unused. Packed color is `$26`. Sixteen RGBA slots live at `$E000`–`$E03F`. CHROUT clobbers `$00`–`$09`. ADR 0024 said programs or later kernal routines poke the table; ADR 0025 said kernal does not write it yet. Specs still say the palette stays unused by kernal code.

## Goals / Non-Goals

**Goals:**

- Four JMP stubs in the `$FFD8` gap, bodies in `$F800` like the rest.
- One palette slot per call, not the whole table.
- PLOT-style ignore when X is out of range.

**Non-Goals:**

- Separate fg/bg setters (packed `$26` is enough).
- Host `initPalette` changes.
- Monitor commands for color.
- Writing `$E040` or the hardware vectors.

## Decisions

1. **Addresses.** SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1` — three-byte JMPs filling `$FFD8`–`$FFE3`, still below CLS `$FFE7`.

2. **SETCOL/GETCOL use A.** Matches CHROUT’s glyph in A. SETCOL is `STA $26` / `RTS`. GETCOL is `LDA $26` / `RTS`. X and Y stay.

3. **Pointer `$0A`/`$0B`.** Not `$00`/`$01`, which CHROUT already clobbers. Four-byte copy with Y = 0..3. X is the slot; ASL twice for `n×4` into a temp (`$08`/`$09` is CHROUT scratch — SETPAL may use `$08`–`$09` for `$E000` base).

4. **X ≥ 16 is a no-op** like PLOT. GETPAL does not write the destination. SETPAL does not write `$E000`.

5. **ADR 0038** supersedes the “kernal must not write `$E000`” part of ADR 0025 / kernal-text. Host `initPalette` remains the boot default.

## Risks / Trade-offs

- [`$0A`/`$0B` overlap user ZP] → Document next to `$24`–`$27`; programs that need both CHROUT and SETPAL keep the pointer above `$09`.
- [Index 16 wraps the table] → CPX #16 BCS out before the copy.
- [GETPAL destination overlaps `$E000`] → Allowed; same as a RAM move.

## Migration Plan

Additive JMP stubs. Rollback is revert `rom/kernal.asm` and restore the palette-unused spec sentence.

## Open Questions

None.
