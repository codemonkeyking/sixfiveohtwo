# kernal-text Specification

## Purpose

Gives 6502 programs C64- and Apple-style text subroutines in high memory so screen writes use JSR instead of host `writeString`.

## Requirements

### Requirement: CHROUT writes a glyph and packed color
JSR to `$FFD2` MUST store accumulator as the glyph at the cursor cell, store the packed color from zero page `$26` into color RAM at the same index, then advance the cursor by one column and wrap at column 80. Cursor column is `$24` and row is `$25`.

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

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`. It MUST NOT write `$FFFA`–`$FFFF`. Palette `$E000`–`$E03F` MUST stay unused by kernal code.

#### Scenario: Vector bytes untouched
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FFFA` is `$AA`
- **AND** memory `$FFD2` is a JMP or JSR opcode
