# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
