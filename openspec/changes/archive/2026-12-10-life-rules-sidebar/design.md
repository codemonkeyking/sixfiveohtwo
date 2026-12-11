# Design

## Context

See proposal.md. Glyph rows stay 80 bytes (`$0400` + `r*80 + c`). `examples/life.asm` already walks row pointers with stride 80, `CPY #80` / `CPY #79`, and blits 1920 cells from `$2000`/`$2800`. CLS still clears the full page. Gosper gun max column is 36.

## Goals / Non-Goals

**Goals:**
- Step and blit only columns 0–49; treat 50–79 as off-board for neighbors.
- Paint `|` and the 26-column panel once after CLS so later blits do not touch them.
- Store the panel as 24 pre-wrapped 26-byte lines (spaces padded).

**Non-Goals:**
- Wrapping Life, a smaller window, host-side word wrap, or changing health/palette.
- Filling columns 77–79 with anything but space.

## Decisions

1. **Same 80-byte stride, narrower inner loop.** `CPY #50` on the cell loop; `count_three` / `count_sides` use `CPY #49` instead of `#79`. Row pointers still `ADC #80`. **Alternative:** compact 50-wide scratch — extra index math for a 50-wide blit.

2. **Blit 50 bytes × 24 rows, stride 80.** Copy `$2000`→`$0400` and `$2800`→`$D800` only for `Y=0..49` each row. **Alternative:** full 1920-byte blit then redraw the panel every generation — wastes cycles and can flicker the `|`.

3. **Static panel table.** After CLS/SETPAL, `|` in column 50, a space in column 51, then 24 lines of `.text` (26 chars, space-padded) in columns 52–77. Color RAM for columns 50–77 is packed `$80` (palette 8 bright green on slot 0). Canonical wrap of the ConwayLife.com four rules (plus a one-sentence intro), 26 columns:

```
Conway's Game of Life
<blank>
Each cell is alive or
dead. Neighbours are the
eight adjacent cells. A
live cell with fewer than
two live neighbours dies
(underpopulation). A live
cell with more than three
live neighbours dies
(overpopulation). A live
cell with two or three
live neighbours lives on.
A dead cell with exactly
three live neighbours is
born.
<blank>
The O color shows how
long a cell has been
alive: dim green for
newborns, up to bright
yellow after 15
generations. Dead cells
stay dark.
```

**Alternative:** CHROUT/PLOT the panel — slower and moves `$24`/`$25`.

4. **Docs only.** README Life row and `docs/kernal.md` Life sentence. No ADR.

## Risks / Trade-offs

- [Scratch still 80-wide with dead cols 50–79] → Blit must not copy those columns or the `|`/panel vanish.
- [Gun still at col 1] → Fits; no seed change unless a cell lands on 50 (it does not).

## Migration Plan

Ship with `examples/life.asm`. Rollback is the previous full-width Life.

## Open Questions

None.
