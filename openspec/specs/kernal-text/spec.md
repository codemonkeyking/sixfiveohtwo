# kernal-text Specification

## Purpose

Gives 6502 programs C64- and Apple-style text subroutines in high memory so screen writes use JSR instead of host `writeString`.

## Requirements

### Requirement: CHROUT writes a glyph and packed color
JSR to `$FFD2` MUST store accumulator as the glyph at the cursor cell, store the packed color from zero page `$26` into color RAM at the same index, then advance the cursor by one column and wrap at column 80. Cursor column is `$24` and row is `$25`. When `$25` is 24 at entry, CHROUT MUST scroll, set `$25` to 23, then write.

#### Scenario: Home glyph via CHROUT
- **GIVEN** a reset processor
- **AND** kernal text is loaded
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$00`
- **AND** memory `$26` is `$70`
- **AND** the accumulator is `$41`
- **WHEN** the program JSRs `$FFD2` then RTS from `$0C00`
- **THEN** memory `$0400` is `$41`
- **AND** memory `$D800` is `$70`
- **AND** memory `$24` is `$01`

#### Scenario: Write after last row scrolls
- **GIVEN** a computer
- **AND** glyph `$41` at row 1 column 0
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$18`
- **AND** memory `$26` is `$70`
- **AND** the accumulator is `$5A`
- **WHEN** the program JSRs `$FFD2` then RTS from `$0C00`
- **THEN** memory `$0400` is `$41`
- **AND** memory `$0B30` is `$5A`
- **AND** memory `$25` is `$17`

### Requirement: SCROLL moves the page up one row
JSR to `$FFEA` MUST copy glyph rows 1–23 onto 0–22 and the matching color bytes, then fill row 23 with `$20` and packed color `$26`. It MUST NOT write `$0B80` or `$DF80`.

#### Scenario: Bottom row becomes the new top
- **GIVEN** a computer
- **AND** glyph `$41` color `$70` at row 1 column 0
- **AND** glyph `$42` color `$12` at row 23 column 0
- **AND** memory `$26` is `$07`
- **WHEN** the program JSRs `$FFEA` then RTS from `$0C00`
- **THEN** memory `$0400` is `$41`
- **AND** memory `$D800` is `$70`
- **AND** memory `$0B30` is `$20`
- **AND** memory `$DF30` is `$07`

### Requirement: RSCROLL moves the page down one row
JSR to `$FFD5` MUST copy glyph rows 0–22 onto 1–23 and the matching color bytes, then fill row 0 with `$20` and packed color `$26`. It MUST NOT write `$0B80` or `$DF80`.

#### Scenario: Top row becomes row 1
- **GIVEN** a computer
- **AND** glyph `$41` color `$70` at row 0 column 0
- **AND** glyph `$42` color `$12` at row 22 column 0
- **AND** memory `$26` is `$07`
- **AND** memory `$0B80` is `$AA`
- **WHEN** the program JSRs `$FFD5` then RTS from `$0C00`
- **THEN** memory `$0450` is `$41`
- **AND** memory `$D850` is `$70`
- **AND** memory `$0B30` is `$42`
- **AND** memory `$0400` is `$20`
- **AND** memory `$D800` is `$07`
- **AND** memory `$0B80` is `$AA`

### Requirement: CLS blanks the page and homes the cursor
JSR to `$FFE7` MUST fill glyphs `$0400`–`$0B7F` with `$20` and color RAM `$D800`–`$DF7F` with `$26`, then set `$24` and `$25` to 0. It MUST NOT write `$0B80`.

#### Scenario: Home and last cell are spaces
- **GIVEN** a computer
- **AND** memory `$0400` is `$41`
- **AND** memory `$26` is `$70`
- **WHEN** the program JSRs `$FFE7` then RTS from `$0C00`
- **THEN** memory `$0400` is `$20`
- **AND** memory `$D800` is `$70`
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$00`

### Requirement: PLOT sets the write cursor
JSR to `$FFED` MUST store X into `$24` and Y into `$25` when X is 0–79 and Y is 0–23. When X is 80 or more, or Y is 24 or more, it MUST leave `$24` and `$25` unchanged. It MUST NOT write glyph or color RAM.

#### Scenario: Center cell
- **GIVEN** a reset computer
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$00`
- **WHEN** the program loads X=`$21` Y=`$0B`, JSRs `$FFED`, then RTS from `$0C00`
- **THEN** memory `$24` is `$21`
- **AND** memory `$25` is `$0B`
- **AND** memory `$0400` is `$00`

#### Scenario: Out of range leaves the cursor
- **GIVEN** a reset computer
- **AND** memory `$24` is `$05`
- **AND** memory `$25` is `$06`
- **WHEN** the program loads X=`$50` Y=`$0B`, JSRs `$FFED`, then RTS from `$0C00`
- **THEN** memory `$24` is `$05`
- **AND** memory `$25` is `$06`

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`. It MUST NOT write `$FFFA`–`$FFFF`. Palette `$E000`–`$E03F` MUST stay unused by kernal code.

#### Scenario: Vector bytes untouched
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FFFA` is `$AA`
- **AND** memory `$FFD2` is a JMP or JSR opcode
