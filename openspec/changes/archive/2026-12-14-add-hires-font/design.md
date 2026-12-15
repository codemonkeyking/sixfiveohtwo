# Design

## Context

Hires pixels are bytes at `y×320+x` in banks 2 and 3 (ADR 0051, 0067). Aux bank 1 is the text bank: `$0400`–`$16FF` used, `$1700` up reserved for sprites. The kernal reaches banks through the memory manager (stash, fetch, fill) and never touches the soft switches. Firmware ROM is `$D100`–`$FFFF`; the free part after the monitor extension (ends before `$DA00`) and after the shell (before `$F000`) was measured by assembling the images: the kernal's largest hole is 116 bytes at `$FD79`, and `$E11D`–`$EFFF` is free.

## Goals / Non-Goals

**Goals:** a fixed-size readable font; storage that costs no ROM; glyphs a program can change; one kernal call.

**Non-Goals:** strings, scrolling, variable sizes, text-mode shapes.

## Decisions

**Size 8×8.** Options: 5×7 in a 6×8 cell (95 glyphs = 475 bytes, 53×25 grid, column-major, needs shifting to draw), 4×6 (80 columns like text mode, hard to read), 8×8 (760 bytes, 40×25, one byte per row, no shifting). Chose 8×8: the row byte maps straight to 8 pixels, the size matches the classic 8-bit ROM fonts, and 768 bytes is small. 80 columns is not a goal because text mode already gives 80×24.

**Storage in bank 1 at `$F800`–`$FAFF`, not ROM.** ROM would be fixed and would compete with kernal growth in a space whose free size is unmeasured. Bank 1 is RAM, so glyphs can be redefined, and the host fills it at create like the palette (ADR 0028). The top of the bank keeps `$1700` onward contiguous for sprites. Cost: a program that does a full bank 1 fill would erase the font.

**Draw through HPLOT.** HCHAR fetches one glyph row byte from bank 1 with the memory manager, then calls HPLOT for each ink pixel (and each clear pixel when the background is opaque). HPLOT already clips and addresses the `BANKSEL` bank, so no read-modify-write or row buffer is needed. Up to 64 HPLOTs per glyph are slower in cycles than row stashes, but the code is small and shares the clipping.

**Font data.** Public-domain 8×8 ASCII bitmaps kept as a Go source file in `internal/computer`, written into bank 1 by `computer.New`. The source of the glyphs is recorded in the ADR.

**Entry point.** `$FFF3` is the first free slot after BCOPY. The body is 155 bytes at `$EF00`, because the largest kernal hole is 116 bytes. Zero page: `$1B` ink, `$1C` background, `$1D` flags are free; the routine also uses `$06`–`$08` and `$1E`–`$22`.

## Risks / Trade-offs

- Code at `$EF00` limits shell growth to `$EEFF`.
- A fill of bank 1 `$F800`–`$FAFF` erases the font.
