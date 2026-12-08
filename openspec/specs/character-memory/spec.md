# character-memory Specification

## Purpose

Gives programs and a later display driver a packed 80×24 glyph-and-color page in RAM so text can be written, copied, and moved without graphics modes.

## Requirements

### Requirement: The text page is 80 by 24 packed cells at $0400
The text page MUST occupy `$0400` through `$12FF`. Each cell MUST be two consecutive bytes: glyph (extended ASCII, `$00`–`$FF`) then color index (`$00`–`$FF`). Row `r` column `c` MUST live at `$0400 + ((r × 80) + c) × 2`. There MUST be no LORES or HIRES mapping.

#### Scenario: Home cell
- **GIVEN** a reset processor
- **WHEN** a cell is written at row 0 column 0 with glyph `$41` and color `$07`
- **THEN** memory `$0400` is `$41`
- **AND** memory `$0401` is `$07`

#### Scenario: Last cell
- **WHEN** the address of row 23 column 79 is computed
- **THEN** it is `$12FE`

### Requirement: Out of range cells leave memory unchanged
A write, copy, or fill whose row is not 0–23 or whose column is not 0–79 MUST throw and MUST NOT change memory.

#### Scenario: Row 24 is rejected
- **GIVEN** a reset processor
- **WHEN** a cell write is requested at row 24 column 0
- **THEN** the write fails
- **AND** memory `$0400` is `$00`

### Requirement: Row copy moves packed cells including overlap
Copying `n` rows from a source row to a destination row MUST copy `n × 160` bytes of packed cells. Overlapping ranges MUST keep the source cells (scroll). Copy MUST NOT change registers or the cycle total.

#### Scenario: Copy one row down
- **GIVEN** row 0 column 0 holds glyph `$41` color `$07`
- **WHEN** 1 row is copied from row 0 to row 1
- **THEN** memory `$04A0` is `$41`
- **AND** memory `$04A1` is `$07`

#### Scenario: Scroll up overlaps
- **GIVEN** row 1 column 0 holds glyph `$42` color `$01`
- **WHEN** 1 row is copied from row 1 to row 0
- **THEN** memory `$0400` is `$42`
- **AND** memory `$0401` is `$01`

### Requirement: Fill writes a glyph and color across a cell range
A fill of `count` cells starting at row `r` column `c` MUST write that glyph and color into each cell in row-major order and MUST wrap only within the text page bounds already validated.

#### Scenario: Fill two cells
- **GIVEN** a reset processor
- **WHEN** two cells are filled from row 0 column 0 with glyph `$20` and color `$00`
- **THEN** memory `$0400` is `$20`
- **AND** memory `$0402` is `$20`
