# Proposal

## Why

Text on the hires page (320×200, 8 bpp) can only be drawn today by plotting pixels one at a time. Programs such as `orbits` and the C games cannot label a picture. The backlog asks for "a font that can be written to the hires screen". This change sizes that font and decides where it lives.

## What Changes

- Add an 8×8 monochrome font for printable ASCII `$20`–`$7E`: 95 glyphs, 8 bytes each, 760 bytes (768 with a blank `$7F` slot). One byte is one pixel row, bit 7 is the leftmost pixel. On 320×200 that gives a 40×25 character grid.
- Store the font in aux bank 1 at `$F800`–`$FAFF`, loaded by `computer.New` like the default palette (ADR 0028). It is RAM, so a program can redefine glyphs, and it leaves `$1700` up free for sprites (backlog item 2).
- Add a kernal call `HCHAR` that draws one glyph on the hires bank `BANKSEL` names, at a pixel position, in a foreground index with an optional background index.
- Record the sizing and placement in a new ADR, and update the memory-map doc and deck slides.

Out of scope: proportional or multi-size fonts, a string call, scrolling hires text, and text-mode glyph shapes (the host window draws those).

## Capabilities

### New Capabilities
- `hires-font`: the font table in bank 1 and the kernal call that draws a glyph on a hires page.

### Modified Capabilities
<!-- None: kernal-bitmap and video-modes requirements do not change. -->

## Impact

- `internal/computer` (font image load), new font data file, `rom/kernal.asm` (HCHAR), `include/kernal.asm` (entry name), `docs/memory-map.md`, `docs/kernal.md`, new ADR and index entry, deck slides `memmap`, `kernal`, `glance`, `next`.
- Kernal ROM grows by the HCHAR routine. The font itself costs no ROM.
