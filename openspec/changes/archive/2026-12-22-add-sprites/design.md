# Design

## Context

See proposal.md for motivation. What shapes the approach:

- Memory-manager commands 7 and 8 (ADR 0116) copy rectangles of whole bytes between banks at no cycle cost. Nothing expands packed pixels.
- Unpacking 256 pixels in 6502 code would take about 6,500 cycles by estimate, so only two or three sprites would fit in 1/60 s (17,050 cycles).
- The rectangle registers end at `$0865`, and `$0866`–`$086F` of their slot is free. A test in `internal/computer/mm_test.go` checks that `$0866` is not a device.
- Bank 1 is in use at `$0400`–`$16FF`, `$F000`–`$F501`, `$F800`–`$FAFF` and `$FC00`–`$FFFF`. `$1700`–`$EFFF` is free.
- ROM has 2,151 free bytes. The largest hole is `$E9C2`–`$EDFF` (1,086). `docs/memory-map.md` still says the shell's image loader fills `$EA00`–`$EDF1`, but the free-ROM test shows that range is empty.
- The jump tables at `$FFB0` and `$E3F1` have no room to grow.

## Goals / Non-Goals

**Goals:** a packed copy that is general enough for rotated pictures and fonts, and a sprite layout that rotation can extend without moving anything.

**Non-Goals:** a sprite list, redraw order or dirty rectangles; packing pixels back from a page; 1-bit or 2-bit depths.

## Decisions

### 4 bits a pixel, expanded when drawn

A sprite takes 128 bytes instead of 256, in the bank and in the program that brings it. The page stays 8-bit, so nothing changes for existing programs, and a palette row chosen at each draw gives one sprite up to 16 color schemes. Two bits would leave three colors. Unpacking at SPRPUT time would keep draws simple but save nothing in bank 1.

### A new command instead of 6502 code

Command `$09` keeps a draw at about the cost of its setup. In hardware it is a nibble mux, the palette row as the upper four data bits, and a zero test on the nibble that holds off the write strobe, next to the comparator command 8 already needs. It reads half as many bytes, so a full sprite takes 384 bus cycles, against 512 for an 8-bit one.

### One register, `MMPAL`

Bits 7–4 are the palette row, bit 0 the starting nibble, bit 1 the direction. The starting nibble is needed to clip at odd columns, and the direction to mirror. `MMLEN` counts pixels, since that is the destination width and what clipping computes. Vertical flip needs nothing new: a source stride of -8 (`$FFF8`) wraps at 16 bits.

Nibble 0 is always left out. `MMKEY` is not used, because a key in page colors would depend on the palette row.

The source and destination must not overlap; no use needs it, and the engine then has no direction to choose.

### 32 sprites at `$2000`

32 sprites take 4 KB. `$1700`–`$1FFF` and `$3000`–`$EFFF` (51,456 bytes) stay free for rotated pictures or later OS state. The offset is the number times 128: the high byte is `$20 + n/2` and bit 0 of the number becomes bit 7 of the low byte, so there is no multiplication. With `BANKSEL` `$01` and the window on, the sprites also appear at CPU `$4000`–`$4FFF`.

### Entries at the top of the hole

SPRPUT `$EDF7`, SPRPLOT `$EDFA`, SPRDRAW `$EDFD`, with their code directly below. The table can grow downward, and the rest of the hole stays in one piece.

### SPRPLOT takes everything in registers

A = color, X = sprite, Y = row × 16 + column. Every Y is a valid pixel, so only the sprite number is checked. Two pixels share a byte, so it fetches the byte to `$00`–`$09`, merges the nibble and stashes it back.

### SPRDRAW takes the palette row and flips in X

X was the one free register. Its high nibble goes to `MMPAL` unchanged; bits 0 and 1 are the flips, not `MMPAL`'s own bits, which the kernal works out from flip and clipping.

### Row 241–255 means -15 to -1

Y is one register, and the shapes treat it as 0–255. A sprite must be able to slide in from the top, and rows 200–255 would otherwise all draw nothing, so the last 15 are used. A 16-bit row would need another zero-page slot. The C wrapper takes an `int`, and draws nothing outside -15 to 199 instead of letting the value wrap.

### Clipping

Each axis gives a skip count (0–15), a visible count, and a first page position. A flipped axis starts at source pixel `15 - skip` and steps back. The work stays in `$00`–`$09`, so `$12`/`$13` is kept and a program can draw several sprites from one position.

### Separate C object

`lib/go65/sprites.s` follows `shapes.s`, so only programs that use sprites carry it.

## Risks / Trade-offs

- [15 colors a sprite, from one palette row] → draw two sprites on top of each other for more, or use commands 7 and 8 with 8-bit pictures.
- [The default palette sets 16 colors, so other rows need SETPAL first] → say so at the entry, and let the example set a second row.
- [A program already keeps data in bank 1 `$2000`–`$2FFF`] → nothing in the repository does; ADR 0119 and `docs/memory-map.md` record the range.
- [Sprites outlive the program that wrote them, so the next one may see old pictures] → document that a program writes its sprites before drawing them.
- [Rows 241–255 differ from the shapes' rule for Y] → state it at the entry, in `docs/kernal.md` and in the include file.
- [The simulator charges nothing for the pixels drawn] → `docs/hardware.md` gains the command, its cost and the extra logic.
