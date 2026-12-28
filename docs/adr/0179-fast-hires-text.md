# 179. Fast text on the hires pages

Date: 2026-12-27

## Status

Accepted

## Context

`HCHAR` turns the 64 bits of a glyph into bytes and copies them row by row, in 2,200 cycles, and a loop in C around it makes that 3,500. A line of 40 characters takes more than eight ticks of 1/60 s then. The memory manager copies a rectangle without one color in a single command, but the font has a bit for each pixel, and the ROM has no room for another routine.

## Decision

- **A library for C programs, `<text.h>`**, not a faster `HCHAR`. It writes a string, so that the place on the page is worked out once.
- **The font waits in bank 1 as bytes**, 64 for each of 96 characters. `text_load` makes it from the font of bits, so changed glyphs work.
- **A second copy has the color.** The masked copy leaves one color out, but does not change the others. So the font is dyed: two commands fill 6 KB with a color and put back what is to be left out. On paper that is the color of the paper: the place of the text is filled with the ink, and each character puts the paper around itself. The ink costs nothing then, which suits panels and scores. Over a picture it is the ink.
- **Two colors are reserved**, 254 and 255, which mark set and clear pixels in the first font. Rejected: choosing them for each call, which needs a new first font when they collide.
- **Keys in braces** come from `rails`, where every line of the panel has some.
- **Text stops at the edge** where `HCHAR` cuts a character. A character is one command only when it is whole.
- Rejected: a new command of the memory manager that expands bits with a color. It would be faster still, but it is hardware for one use ([ADR 0103](0103-hardware-design.md)).

## Consequences

- A line of 40 characters takes 5,500 cycles, and a step of the cursor in `rails` writes its lines in one tick.
- 12 KB of bank 1 are taken in a program that uses it, `$AE00`–`$DDFF`.
- Assembly programs keep `HCHAR`.
