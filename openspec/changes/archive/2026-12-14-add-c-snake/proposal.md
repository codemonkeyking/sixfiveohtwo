# Proposal

## Why

The C toolchain (ADR 0071) has only small demos: `hello.c`, `cecho.c`, and `cplot.c`. A real-time text game shows C driving the kernal, the key latch, and frames end to end, much as `ttt.asm` does for assembly.

## What Changes

- New `examples/bin/snake.c`, run as `snake` from the OS shell. It is an 80x24 text-mode snake game: a walled field, a score row, arrow keys or WASD to steer, food from `k_rnd`, growth, and speed-up. Hitting a wall or the snake's own body ends the game. Then Return plays again, and Esc or `q` returns to the shell.
- One step a tick. Each tick runs `k_frame()` to show the page and latch a key, then `k_wait(n)` for pacing.
- **Depends on [add-kernal-wait](../add-kernal-wait/proposal.md)**, which adds `k_wait`. Apply that change first. Nothing else is missing from the kernal: arrows reach `KEYLAT` as `$08`/`$15`/`$10`/`$0E`, and cells are drawn with `k_plot`, `k_setcol`, and `k_chrout`.
- Docs: `docs/c.md` running list, README examples, deck `examples` slide.

## Capabilities

### New Capabilities
- `snake-game`: the snake example's rules, controls, and screen.

### Modified Capabilities
(none)

## Impact

- New `examples/bin/snake.c`, new `features/snake.feature` (Godog, on the OS shell with `examples/` files).
- `docs/c.md`, `README.md`, `docs/deck/slides/examples.html` (and `next`).
- No kernal, runtime, or Go changes beyond add-kernal-wait.
