# Proposal

## Why

The text page already shows static copy, a hue wheel, and a 3×3 game. Operators need a full-screen 6502 demo that evolves, so they can see CHROUT/PLOT, per-cell foreground color, and BRK frames work together on the 80×24 window.

## What Changes

- Add `examples/life.asm`: Conway’s Game of Life on the 80×24 glyph page, seeded with a Gosper glider gun, live cells as `O`, dead cells as space, and foreground nibble as cell health.
- Seed a 16-slot health palette (young dim, older brighter) so fg color is visible without SETPAL each frame.
- Step generations with BRK between paints; RTS when `$27` is set (same key-peek as `examples/wheel.asm`).
- Name `make life` / `examples/life.asm` in the Makefile, README, and kernal notes.

## Capabilities

### New Capabilities

- `game-of-life`: 6502 Life on the text page — B3/S23, Gosper gun seed, `O` live cells, fg health, BRK frames until a key.

### Modified Capabilities

- `text-display`: runnable Life example on the 80×24 page.
- `project-readme`: name `examples/life.asm`.

## Impact

`examples/life.asm`, Makefile, README, `docs/kernal.md`. No kernal, CPU, or go65 changes: CLS, PLOT, CHROUT, SETCOL, SETPAL, and BRK key peek already exist.
