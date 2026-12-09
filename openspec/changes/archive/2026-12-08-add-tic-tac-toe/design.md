# Design

## Context

See proposal.md Why. Display and keys already exist. `$FFE1`–`$FFE3` is GETPAL; `$FFE4`–`$FFE6` is free before CLS `$FFE7`. Monitor ZP is `$1F`–`$36`. Kernal scratch is `$00`–`$09`. Palette pointer is `$0A`/`$0B`.

## Goals / Non-Goals

**Goals:**

- One JMP RND in the `$FFE4` gap.
- One `$0C00` game that draws with PLOT/CHROUT and blocks on RDKEY.
- Host runner that reprints `formatTextPage` whenever the CPU pauses at `$FD0C`.

**Non-Goals:**

- Random who-goes-first.
- Unbeatable table of all games.
- CHRIN / line editor.
- Mouse or cursor-key cell pick.

## Decisions

1. **RND seed `$0C`/`$0D`.** Away from CHROUT scratch and the monitor. 16-bit xorshift (shift/eor), return the low byte in A. Alternative: host `Math.random` — rejected; the 6502 must own the byte.

2. **Opening is always center.** Satisfies “computer goes first” without RND. RND is only for a later empty-cell pick after win/block/center.

3. **Cells 1–9 in reading order.** Key `$31` is top-left. Empty cells draw the digit; filled cells draw `X` or `O`.

4. **Board in `$10`–`$18`.** 0 empty, 1 X, 2 O. Fits under monitor `$1F`.

5. **`examples/ttt.js` uses `runHosted` / pause at RDKEY**, not BRK frames. Tests inject `readKey` the same way as RDKEY unit tests.

6. **ADR 0039** for RND. Game stays an example, not ROM.

## Risks / Trade-offs

- [RND period is short] → Fine for nine cells; tests poke the seed.
- [Human can still win] → Win/block is “basic,” not perfect play.
- [CHROUT CR is not newline] → Draw each row with PLOT.

## Migration Plan

Additive JMP. Rollback is revert `rom/kernal.asm` and delete `examples/ttt.*`.

## Open Questions

None.
