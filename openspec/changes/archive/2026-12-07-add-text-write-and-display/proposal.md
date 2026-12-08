# Proposal

## Why

The text page can be poked a cell at a time, but there is no string writer and no `display.js` to show 80×24 cells on a terminal. Background color is also missing: the color byte is a single 256-entry index.

## What Changes

- **BREAKING:** Glyphs occupy `$0400`–`$0B7F`; color indices occupy `$D800`–`$DF7F`; 16 RGBA colors occupy `$E000`–`$E03F`. The color byte is `(foreground << 4) | background` (0–15 each), indexing that table.
- Add host string-write helpers in `text.js` (`writeString` wrapping within the page).
- Add `display.js` that formats the text page as 24 ANSI lines for stdout. There is no display module today.
- Add `examples/lorem.js` that writes Lorem Ipsum until the 80×24 page is full, with a different palette per copy and per-glyph foregrounds only on the black-background copy, then prints the page.
- `cpu.js` and the monitor session stay free of display code.

## Capabilities

### New Capabilities

- `text-write`: Write a string into the text page with packed fg/bg, wrapping at column 80.
- `text-display`: Render the 80×24 page as ANSI text.

### Modified Capabilities

- `character-memory`: Split glyph and color planes; color byte is fg/bg nibbles.
- `project-readme`: Name `display.js` and the Lorem example.

## Impact

- `text.js`, new `display.js`, `examples/lorem.js`. Lint `display.js`.
- ADR 0022 for nibble packing; ADR 0023 for split planes; ADR 0024 for the RGBA table. 0021 packed layout is superseded.
- Unit tests for pack/writeString/render. Example is a runnable script, not a renderer in the REPL.
