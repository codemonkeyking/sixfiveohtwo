# Design

## Context

See proposal.md — Why. Kernal bodies start at `$F800`. Jump stubs occupy `$FFD2`–`$FFEF`; PLOT uses the last three bytes. CHROUT writes one glyph and wraps to column 0 at column 80. `$0A`/`$0B` is PALPTR. Scratch `$00`–`$09`. Next ADR is 0050.

## Goals / Non-Goals

**Goals:**

- One WRAP body plus `* = $FFCF` / `JMP wrap`.
- Lookahead: fill a line from the current word, wrapping at the last space that still fits; otherwise hard-break at the last column.
- `$0A` newline to start column; NUL stop; CHROUT (or equivalent cell write) so row 24 still scrolls.

**Non-Goals:**

- `$0D` as newline (stays a glyph, same as CHROUT).
- Length-prefixed or UTF-8 text.
- Changing CHROUT’s own wrap.
- Tabs.

## Decisions

1. **Stub `$FFCF`.** Three free bytes immediately before CHROUT. Alternative: shrink kernal top and move PLOT — more churn.

2. **Pointer `$0E`/`$0F` (TXTPTR).** PALPTR is SETPAL. `$0E`/`$0F` are unused by the kernal. Caller sets them; WRAP may advance the pointer to the terminator. Alternative: reuse PALPTR — would surprise SETPAL users.

3. **X,Y = start col/row; A = last column.** Matches PLOT. `A = 0` means 79, so a typical `LDA #0` / `JSR WRAP` fills the full width. Last column is inclusive. Start column must be ≤ last column; if not, WRAP still RTS without writing (leave processor… user said wrap; I’ll clamp: if X > last, treat last as X). Simpler: require X ≤ last; invalid does not write. Spec didn’t cover invalid; design: if A ≠ 0 and A < X, use A as last anyway and write nothing useful — actually **if last < start, RTS with no writes**.

4. **NUL-terminated.** Matches `.text` / `.byte 0` examples.

5. **Algorithm.** Keep left margin = entry X. Scan: on `$00` RTS; on `$0A` row++, col=margin (CHROUT-style scroll if row hits 24); on space, if current col would exceed last after this space, skip the space and newline at margin; else CHROUT the space. On other bytes, if col > last, newline then CHROUT. For “break on spaces”: before emitting a non-space, if remaining word (until space/NUL/LF) does not fit, newline first unless already at margin (then hard-break).

6. **Example:** `examples/lorem.asm` JSRs KWRAP once per palette chunk instead of the per-character loop.

7. **ADR 0050** records WRAP calling convention and `$FFCF`.

## Risks / Trade-offs

- [Word longer than width] → Hard-break at last column (spec).
- [Row 24] → Same as CHROUT: SCROLL then write on 23.
- [WRAP uses CHROUT] → Spaces and letters get packed color; `$00`–`$05` clobbered.

## Migration Plan

Add body + stub; include + docs; tests; lorem. Rollback: drop stub and body.

## Open Questions

None.
