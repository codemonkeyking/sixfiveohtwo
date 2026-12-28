# Proposal

## Why

`HCHAR` takes about 2,200 cycles for a character, so a line of 40 takes five ticks. `rails` writes six lines for each move of the cursor.

## What Changes

- `<text.h>`, a library for C programs that writes a string on a hires page with one command of the memory manager for each character, on a plain color or over a picture, with keys in braces in a color of their own.
- `rails` writes with it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `hires-font`: text from C programs.

## Impact

- `examples/src/lib/text.asm`, `examples/lib/mcc/text.h`, `examples/bin/rails.c`, `docs/text-h.md`, `docs/memory-map.md`, ADR 0179
