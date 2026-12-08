# Proposal

## Why

Programs can only place CHROUT by storing `$24`/`$25` themselves. Hello World after a scroll belongs in the middle of the 80×24 page, so the kernal needs a JSR that sets column and row.

## What Changes

- Add kernal PLOT at `$FFED`: X is column, Y is row; store into `$24`/`$25` when X is 0–79 and Y is 0–23; otherwise leave those bytes unchanged.
- After `hello.asm` scrolls Lorem off, PLOT to row 11 column 33 (center of “Hello, World!”), then CHROUT the string.
- Name `$FFED` on the memory map and README kernal line.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `kernal-text`: PLOT at `$FFED` moves the write cursor.
- `character-memory`: Name `$FFED` on the kernal map.
- `text-display`: Hello example centers the greeting with PLOT.

## Impact

`rom/kernal.asm`, `docs/memory-map.md`, `README.md`, `examples/hello.asm`, `test/computer.test.js`, `test/display.test.js`, ADR 0031.
