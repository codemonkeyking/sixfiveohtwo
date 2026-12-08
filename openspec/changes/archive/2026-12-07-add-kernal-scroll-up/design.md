# Design

## Context

See proposal.md Why. CHROUT in `rom/kernal.asm` RTS without write when `$25 >= 24`. Host `copyRows` already moves both planes. Palette `$E000` and vectors `$FFFA`–`$FFFF` stay off-limits. Scratch `$00`–`$05` is CHROUT’s.

## Goals / Non-Goals

**Goals:**

- 6502 copy of 1840 glyph bytes and 1840 color bytes overlapping downward, then 80-byte fills.
- CHROUT calls SCROLL when `$25` is 24, then writes on row 23.

**Non-Goals:**

- Scroll down, insert line, hardware scroll register.
- Changing host `copyRows`.
- Recoloring `$E000`.

## Decisions

- **`$FFEA` JMP scroll.** Free in `$FDEF`–`$FFF9`. Not a C64 vector we already mimic (`$FFD2`, `$FDED`). Alternative: only an internal label — rejected; the user asked for a kernal routine.
- **Copy source at dest+80 first** so overlap keeps row 1. Two pointer loops (glyphs `$0400`, colors `$D800`). Alternative: JSR host `copyRows` via BRK — rejected; kernal stays 6502.
- **Blank last row with `$20` and `$26`.** Space plus current packed color. Alternative: `$00` glyphs — rejected; display would show `.`.
- **CHROUT: if `$25 >= 24` then JSR scroll, `$25 = 23`, then existing write.** Do not abort. SCROLL itself does not change `$24`/`$25`.
- **ADR 0029.** Kernal scroll vs JavaScript `copyRows`.

## Risks / Trade-offs

- [1840-byte copy is slow] → Acceptable; GO limit is already 1,048,576.
- [SCROLL clobbers `$00`–`$05`] → CHROUT recomputes addresses after the JSR.
- [Lorem fills 1920 cells then sees `$25=24`] → It already stops; no example change required.

## Migration Plan

Ship SCROLL and CHROUT together. Rollback is previous `rom/kernal.asm`.
