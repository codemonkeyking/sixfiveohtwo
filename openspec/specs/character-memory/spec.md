# character-memory Specification

## Purpose

Gives programs and a later display driver a packed 80×24 glyph-and-color page in RAM so text can be written, copied, and moved without graphics modes.

## Requirements

### Requirement: Glyphs at $0400 and colors at $D800
Glyphs MUST occupy text bank (aux bank 1) `$0400` through `$0B7F` (80×24, one byte per cell). Colors MUST occupy text bank `$0B80` through `$12FF` at the same index. The color byte high nibble is foreground 0–15 and the low nibble is background 0–15. Each index MUST select RGBA at text bank `$1300 + (n × 4)`. Row `r` column `c` MUST use index `(r × 80) + c`. Main memory `$0400`–`$16FF` MUST NOT hold the text page. There MUST be no LORES or HIRES text mapping.

#### Scenario: Home cell
- **GIVEN** a fresh text bank
- **WHEN** a cell is written at row 0 column 0 with glyph `$41` and color `$07`
- **THEN** text bank `$0400` is `$41`
- **AND** text bank `$0401` is `$00`
- **AND** text bank `$0B80` is `$07`
- **AND** main memory `$0400` is unchanged

#### Scenario: Last cell
- **WHEN** the glyph address of row 23 column 79 is computed
- **THEN** it is text bank `$0B7F`
- **AND** the color address is text bank `$12FF`

### Requirement: Out of range cells leave memory unchanged
A write, copy, or fill whose row is not 0–23 or whose column is not 0–79 MUST throw and MUST NOT change memory.

#### Scenario: Row 24 is rejected
- **GIVEN** a reset processor
- **WHEN** a cell write is requested at row 24 column 0
- **THEN** the write fails
- **AND** text bank `$0400` is `$00`

### Requirement: Row copy moves both planes including overlap
Copying `n` rows MUST copy `n × 80` glyph bytes and `n × 80` color bytes. Overlapping ranges MUST keep the source cells (scroll). Copy MUST NOT change registers or the cycle total.

#### Scenario: Copy one row down
- **GIVEN** row 0 column 0 holds glyph `$41` color `$07`
- **WHEN** 1 row is copied from row 0 to row 1
- **THEN** text bank `$0450` is `$41`
- **AND** text bank `$0BD0` is `$07`

#### Scenario: Scroll up overlaps
- **GIVEN** row 1 column 0 holds glyph `$42` color `$01`
- **WHEN** 1 row is copied from row 1 to row 0
- **THEN** text bank `$0400` is `$42`
- **AND** text bank `$0B80` is `$01`

### Requirement: Fill writes a glyph and color across a cell range
A fill of `count` cells starting at row `r` column `c` MUST write that glyph and color into each cell in row-major order and MUST wrap only within the text page bounds already validated.

#### Scenario: Fill two cells
- **GIVEN** a reset processor
- **WHEN** two cells are filled from row 0 column 0 with glyph `$20` and color `$00`
- **THEN** text bank `$0400` is `$20`
- **AND** text bank `$0401` is `$20`

### Requirement: Kernal text occupies $F800–$FFEF
The map MUST reserve `$F800`–`$FFEF` for kernal text routines. Text-aware user programs MUST load at `$0A00`. Cursor column `$24`, row `$25`, and packed color `$26` MUST be the kernal zero-page slots. The map MUST name `$F000`–`$F7FF` as the monitor, `$FD0C` as RDKEY, `$0200`–`$02FF` as the monitor line buffer, and `$27` as the key latch.

#### Scenario: Program origin stays $0C00
- **WHEN** a reader looks at the memory map
- **THEN** `$0A00` is named for programs and `$F800` is named for kernal text
- **AND** `$FFEA` is named for SCROLL
- **AND** `$FFED` is named for PLOT
- **AND** `$FFD5` is named for RSCROLL
- **AND** `$FFD8` is named for SETCOL
- **AND** `$FFDB` is named for GETCOL
- **AND** `$FFDE` is named for SETPAL
- **AND** `$FFE1` is named for GETPAL
- **AND** `$FFE4` is named for RND
- **AND** `$F000` is named for the monitor
- **AND** `$FD0C` is named for RDKEY
- **AND** `$0200` is named as the monitor line buffer
- **AND** `$27` is named as the key latch
- **AND** `$0A` is named as the palette pointer
- **AND** `$0C` is named as the RND seed

### Requirement: The map names the kernal entries and their pointers
The map MUST name SCROLL at `$FFEA`, PLOT at `$FFED`, RSCROLL at `$FFD5`, SETCOL at `$FFD8`, GETCOL at `$FFDB`, SETPAL at `$FFDE`, GETPAL at `$FFE1` and RND at `$FFE4`. It MUST name the palette pointer `$0A`/`$0B` and the RND seed `$0C`/`$0D`.

#### Scenario: A pointer has both its bytes
- **WHEN** a reader looks up zero page in the memory map
- **THEN** `$0A`/`$0B` is named as the palette pointer
- **AND** `$0C`/`$0D` is named as the RND seed
