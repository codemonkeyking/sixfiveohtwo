# 24. Sixteen-entry RGBA palette

Date: 2026-12-07

## Status

Accepted

Addresses superseded by [ADR 0064](0064-rom-above-d000.md).

## Context

Foreground and background nibbles were treated as ANSI color numbers (0–15). That makes the 16 names fixed (red, blue, …) and is not something a 6502 program can retune. A later display wants real colors. 256×256 RGBA per cell would explode the color plane.

## Decision

Keep 16 foreground and 16 background indices in the `$D800` color byte. Those indices select one of 16 RGBA entries at `$E000`–`$E03F` (4 bytes each: R, G, B, A). Fg and bg share the same table. `initPalette` loads a CGA-like default. `display.js` uses RGB for truecolor SGR (`38;2` / `48;2`) and leaves A in RAM for later. `cpu.js` does not load the table.

## Consequences

- Programs or later kernal routines poke `$E000+(n×4)` to recolor every cell that uses index `n`. Boot load is `createComputer` (ADR 0028).
- ANSI 16-color SGR (`37;40`) is no longer the display encoding.
- Host helpers must not write `$E040`.
