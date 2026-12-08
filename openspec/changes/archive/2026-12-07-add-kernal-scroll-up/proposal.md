# Proposal

## Why

CHROUT currently drops a glyph when the cursor row is 24. A full 80×24 page cannot take another character without host `copyRows`. Programs need a kernal JSR that scrolls both text planes up one line, the way a terminal does.

## What Changes

- Add a kernal SCROLL entry at `$FFEA` that moves rows 1–23 to 0–22 in glyphs and color RAM, then fills row 23 with space and the packed color in `$26`.
- **BREAKING** for writers that relied on CHROUT ignoring a glyph at row 24: CHROUT MUST scroll, set the row to 23, then write.
- Document `$FFEA` in the memory map and README kernal line.
- ADR 0029 for kernal scroll vs host `copyRows`.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `kernal-text`: SCROLL at `$FFEA`; CHROUT scrolls instead of aborting at row 24.
- `character-memory`: Name `$FFEA` on the kernal map.

## Impact

- `rom/kernal.asm`, `test/computer.test.js` (or kernal tests), `docs/memory-map.md`, `README.md`, ADR 0029.
- Host `copyRows` stays for JavaScript writers. `cpu.js` unchanged.
- Lorem still fills exactly 1920 cells and stops when `$25` is 24, so it need not scroll.
