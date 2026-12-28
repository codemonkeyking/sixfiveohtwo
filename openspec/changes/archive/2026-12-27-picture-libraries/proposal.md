# Proposal

## Why

`lunar` and `rails` each have pictures, panels, small letters, polygons and strokes in a form of their own, and the next game would write them again.

## What Changes

- `<pics.h>`: pictures of 16×16 bytes in bank 1 that one copy draws, also at the edges of the page.
- `<shape.h>`: polygons and strokes from tables of bytes, with a size.
- `<text.h>` gains panels and letters of 3×5 pixels.
- `lunar` and `rails` use them.

## Capabilities

### New Capabilities

- `picture-library`: pictures, polygons and strokes for C programs.

### Modified Capabilities

- `hires-font`: panels and small letters.

## Impact

- `examples/src/lib/`, `examples/lib/mcc/`, `examples/bin/lunar.c`, `examples/bin/rails.c`, docs, ADR 0180
