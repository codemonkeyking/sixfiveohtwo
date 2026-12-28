# hires-font Specification

## Purpose

Lets 6502 programs write text on the 320×200 hires page with an 8×8 font held in aux bank 1, without plotting each pixel themselves.

## Requirements

### Requirement: Bank 1 holds an 8×8 font for ASCII $20–$7E
After computer create, bank 1 `$F800`–`$FAFF` MUST hold 96 glyphs of 8 bytes each. Glyph for character `c` (`$20`–`$7F`) MUST start at `$F800 + (c − $20) × 8`. Each byte MUST be one pixel row, top first, bit 7 the leftmost pixel, a set bit being ink. The glyph for space and for `$7F` MUST be all zero. Create MUST NOT write other bank 1 bytes above `$16FF`.

#### Scenario: Letter A has ink
- **WHEN** a computer is created
- **THEN** bank 1 `$F800 + ($41 − $20) × 8` through `+7` are not all zero

#### Scenario: Space is blank
- **WHEN** a computer is created
- **THEN** bank 1 `$F800`–`$F807` are `$00`

### Requirement: HCHAR draws one glyph on the hires bank
JSR `$FFF3` (HCHAR) MUST draw the glyph for the character in A with its left edge at X (`$12`/`$13`) and its top row at Y (the Y register) on the hires bank `BANKSEL` names. Ink pixels MUST use the index in `$1B`. Clear pixels MUST use the index in `$1C` when bit 7 of `$1D` is set and MUST be left unchanged otherwise. A character outside `$20`–`$7E` MUST draw as `$7F`. HCHAR MUST keep `$12`/`$13`.

#### Scenario: Glyph at the origin
- **GIVEN** a computer with kernal loaded and `BANKSEL` `$02`
- **AND** X is 0, Y is 0, `$1B` is `$07`, `$1D` is `$00`
- **WHEN** the program JSRs `$FFF3` with A = `$41`
- **THEN** bank 2 offset `y × 320 + x` is `$07` exactly where glyph row y has bit (7 − x) set, for x and y in 0–7
- **AND** all other bank 2 bytes are unchanged

#### Scenario: Opaque background
- **GIVEN** bank 2 offsets 0–7 are `$FF`
- **AND** `$1C` is `$03` and bit 7 of `$1D` is set
- **WHEN** the program draws space at (0,0)
- **THEN** bank 2 offsets 0–7 are `$03`

#### Scenario: Transparent background
- **GIVEN** bank 2 offset 0 is `$EE` and bit 7 of `$1D` is clear
- **WHEN** the program draws space at (0,0)
- **THEN** bank 2 offset 0 is `$EE`

### Requirement: HCHAR clips at the page edges
Pixels with X outside 0–319 or Y outside 0–199 MUST NOT be written, and the rest of the glyph MUST still draw. X ≥ 320 or Y ≥ 200 for the origin MUST draw nothing. HCHAR MUST NOT write the other hires bank or the text bank.

#### Scenario: Clipped at the right edge
- **GIVEN** X is 316 and Y is 0 and the background is opaque
- **WHEN** the program draws space
- **THEN** columns 316–319 are written and offset 320 (row 1, column 0) is unchanged

#### Scenario: Off the page
- **WHEN** the program draws at Y = 200, or at X = 320
- **THEN** no bank byte changes

### Requirement: HCHAR stays within a cycle limit
HCHAR MUST draw a glyph that lies fully on the page in at most 4,000 cycles, whether or not it paints the clear pixels. The pixels it draws MUST be the same as before.

#### Scenario: Measure a glyph
- **GIVEN** `A` at X = 20, Y = 10
- **WHEN** a test counts HCHAR's cycles with bit 7 of `$1D` clear, then set
- **THEN** each count is at most 4,000

#### Scenario: Ink equals the usual key
- **GIVEN** ink `$00`, then ink `$FF`, with bit 7 of `$1D` clear
- **WHEN** a program draws `A` over a page of `$33`
- **THEN** the ink pixels hold the ink color and the others stay `$33`

### Requirement: C programs write fast text with text.h
After `text_load`, `text_put(x, y, s, color)` of `<text.h>` MUST write a string on the page of `BANKSEL` with the pixels that `HCHAR` draws, over the picture, or after `text_paper(color)` on that color. Colors 254 and 255 are excepted. A character that does not fit in its row whole, and a text that starts below row 192, MUST be left out.

#### Scenario: The same pixels
- **WHEN** all characters are written with `text_put` on one page and with `k_hchar` on the other
- **THEN** the pages are equal, on paper and over a picture

### Requirement: Fast text is fast
`text_put` MUST write a line of 40 characters on paper in at most 5,600 cycles, a third of a tick.

#### Scenario: A line
- **WHEN** the timer counts the cycles of a line of 40 characters
- **THEN** they are fewer than 5,600

### Requirement: Keys in a text stand out
After `text_keys(color)`, what stands in braces MUST have that color, and the braces MUST not show, neither on the page nor in `text_width`.

#### Scenario: A key
- **WHEN** `{M}ove` is written after `text_keys(4)`
- **THEN** the page has `Move` with the `M` in color 4

### Requirement: Text in panels
After `text_panel(y, lines, paper)` of `<text.h>` has cleared that many lines from row `y` on, `text_line(n, s, color)` MUST make line `n` show only that text, and `text_right(n, s, color)` MUST write at its right end over what is there.

#### Scenario: A line is replaced
- **WHEN** line 0 is written twice, and then a text at its right end
- **THEN** it shows the second text on the left and the third on the right

### Requirement: Small letters
`text_small(x, y, s, color)` MUST write capital letters and digits of 3 by 5 pixels, 4 columns apart, over the picture. Small letters MUST look like capitals, and other characters MUST be blank.

#### Scenario: A name on a map
- **WHEN** a program writes `Ab-1` with `text_small`
- **THEN** the page has the pixels of `AB 1`, and the picture between them
