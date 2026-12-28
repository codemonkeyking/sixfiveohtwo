# 180. Libraries for pictures, panels and outlines

Date: 2026-12-27

## Status

Accepted

## Context

`lunar` kept its sprites in bank 1 as bytes, because one copy of the memory manager is ten times as fast as `SPRDRAW`, and left the edges of the page to `SPRDRAW`. `rails` wrote panels of lines, with small letters on its map. `lunar` had polygons and strokes in tables, each with a loop in C around `FPOLY`. The next game would write all of it again.

## Decision

- **`<pics.h>`** has the pictures of `lunar`, with the edges: a picture that is cut is still one copy, of fewer rows and columns. A picture has its palette row and direction from `pic_load`, so what is drawn often is worked out once.
- **Panels are a part of `<text.h>`**, as they need nothing else: a place, lines that replace what was there, and text at the right end. The small letters of `rails` came along, with digits.
- **`<shape.h>`** has polygons and strokes with a size, from tables of bytes, which are half as large as the tables of `int`s that `FPOLY` takes.
- **All three are assembly**, like the rest of the library. `.need` leaves out what a program does not use ([ADR 0164](0164-programs-get-what-they-use.md)).
- **Strokes come one at a time**, not a character at once. Music without interrupts has to go on between two of them.
- Not taken over: menus. `rails` has one question that takes a digit, and its other keys do something different on each page. A function that waits for a key would also have to know what goes on meanwhile.
- `xmas` stays as it is. Its reindeer and smoke change their palette row all the time, and it has no panels.

## Consequences

- `lunar` is 400 bytes shorter and its notes are at most 4,150 cycles late, from 4,600. The turned lanterns are kept as bytes too, by `lunar` itself, as they have 24 columns.
- `rails` has only its colors and texts left of what it had for panels.
- Pictures share bank 1 with turned sprites and the fonts of `<text.h>`. [`docs/pics-h.md`](../pics-h.md) says who has what.
