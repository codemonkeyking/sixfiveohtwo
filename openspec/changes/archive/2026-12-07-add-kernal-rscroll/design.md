# Design

## Context

See proposal.md Why. SCROLL at `$FFEA` copies rows 1–23 onto 0–22, then blanks row 23. PLOT occupies `$FFED`–`$FFEF`. `$FFD2` is a three-byte JMP, so `$FFD5`–`$FFD7` are free before `$FDED`.

## Goals / Non-Goals

**Goals:**

- Overlapping copy down in both planes, then blank row 0 from `$26`.
- Hello greeting on row 11 moves to row 23 with 12 calls.

**Non-Goals:**

- CHROUT calling RSCROLL.
- Changing `$24`/`$25`.
- Extending the kernal window past `$FFEF`.

## Decisions

- **`$FFD5` JMP rscroll.** Alternative: `$FFF0` — rejected; that is past `$FFEF`. Alternative: squeeze after `$FFEF` by moving PLOT — rejected; keep PLOT where it is.
- **Copy from the high end.** Dest last glyph `$0B7F`, source `$0B2F`, 1840 bytes, decrement. Same for color `$DF7F`/`$DF2F`. Alternative: copy low-to-high — rejected; it would smear.
- **hello.asm:** after the greeting loop, `LDA #12` `STA $34`, then `JSR $FFD5` `BRK` `DEC $34` until zero. `$34` already counts SCROLL-off; do not use X.
- **`examples/rscroll.asm`:** CLS, numbered rows like `scroll.asm`, then three `$FFD5` with BRK. `rscroll.js` calls `play` from `scroll.js`.

## Risks / Trade-offs

- [RSCROLL clobbers X] → Hello uses `$34`.
- [12 vs 11 remaining rows] → Greeting starts on row 11; 12 downs lands on 23.

## Migration Plan

Ship RSCROLL, the example, and hello together. Rollback is previous `rom/kernal.asm` and `examples/hello.asm`.
