# Proposal

## Why

SCROLL only moves the page up. Programs need the opposite so a line of text can walk down the screen. Hello World is currently left on row 11.

## What Changes

- Add kernal RSCROLL at `$FFD5`: copy glyph rows 0–22 onto 1–23 (and matching color bytes), then fill row 0 with `$20` and packed color `$26`. Do not write `$0B80` or `$DF80`.
- Add `examples/rscroll.asm` and a runner that BRKs between frames, mirroring the SCROLL demo.
- After `hello.asm` prints the greeting, RSCROLL it down to row 23 (BRK between frames, 12 calls).
- Name `$FFD5` on the memory map and README kernal line.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `kernal-text`: RSCROLL at `$FFD5` moves the page down one row.
- `character-memory`: Name `$FFD5` on the kernal map.
- `text-display`: Dedicated reverse-scroll example; hello walks the greeting to the last row.

## Impact

`rom/kernal.asm`, `docs/memory-map.md`, `README.md`, `examples/rscroll.asm`, `examples/rscroll.js`, `examples/hello.asm`, `test/computer.test.js`, `test/display.test.js`, ADR 0032.
