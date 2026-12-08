# Design

## Context

See proposal.md Why. `text.js` already pokes packed `[glyph, color]` cells. There is no `display.js`. ADR 0021 treated color as a 256-entry index. `cpu.js` must not import display. Coverage still targets `cpu.js` / `cpu/*` / `index.js`.

## Goals / Non-Goals

**Goals:**
- `packColor` / `writeString` in `text.js`
- `formatTextPage` in `display.js` (string, no I/O) so tests do not need a TTY
- Runnable `examples/lorem.js`

**Non-Goals:**
- Wiring display into the hex-monitor REPL
- 256×256 fg/bg
- Truecolor ANSI, fonts, or a windowed UI
- Apple AUX 80-column mapping or a 40×25 C64 screen

## Decisions

### Split glyph and color planes; nibble-pack the color byte

Glyphs `$0400`–`$0B7F`, color indices `$D800`–`$DF7F`, RGBA table `$E000`–`$E03F` (16×4). `(fg << 4) | bg` indexes that table. Alternative: packed two-byte cells — rejected. Alternative: nibble-as-ANSI — rejected; programs cannot retune RGB. `copyRows` does two 80-byte `copyWithin` calls. Display uses `38;2`/`48;2`.

### `writeString` validates then writes

Count wrapped cells first; if the run would pass row 23 column 79, throw and write nothing. Then `writeCell` each glyph and color. Newline is not special (Lorem is spaces).

### Display is ANSI 16-color, not the monitor

`display.js` maps palette RGB to SGR `38;2`/`48;2`. `cpu.js` and `monitor.js` do not import it. Alternative: print from `index.js` after every line — rejected; the REPL stays a hex monitor.

### ADR 0022 and 0023

0022 keeps nibble packing. 0023 splits the planes. 0024 adds the `$E000` RGBA table.

## Risks / Trade-offs

- [16 colors feels like a downgrade from 256] → Document that 256×256 needs a later layout change; two 80-byte copies per row stay cheap.
- [ANSI on a dumb log is noisy] → Tests assert glyphs and that SGR codes for the packed nibbles appear; the example is the human view.
- [Partial write on overflow] → Validate length first.

## Migration Plan

Ship with `npm test`, lint, BDD, and audit. Rollback is the previous `main`.

## Open Questions

None.
