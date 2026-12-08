# Proposal

## Why

A later display driver needs a place in the 64KiB map to read an 80×24 text screen. The simulator has only a flat RAM array today, with no agreed character or color layout.

## What Changes

- Reserve a linear 80-column by 24-row text page at `$0400` (Apple IIe / C64 page-1 base), 1920 cells of two bytes each: glyph then 256-color index (3840 bytes, `$0400`–`$12FF`).
- Export host helpers to poke a cell and to copy or fill row-aligned ranges with `Uint8Array.copyWithin` / `fill` so scroll and block move stay one memory operation.
- Leave LORES/HIRES, fonts, RGB palettes, and the display driver out of this change.
- `cpu.js` stays free of display code. Existing `$0800` GO examples remain valid RAM; they sit inside this page, so text-aware programs should load at `$1300`.

## Capabilities

### New Capabilities

- `character-memory`: 80×24 packed glyph+color cells, cell addressing, and row copy/fill.

### Modified Capabilities

- `project-readme`: Name `text.js` in the public layout and the text-page range.

## Impact

- New `text.js` imported by tests and a future driver, not by `cpu.js`.
- ADR for packed linear cells vs Apple interleaved 80-col and C64 split screen/color RAM.
- Unit tests for address math, poke, overlapping row copy, and fill. No renderer.
