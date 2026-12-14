# text-write Specification

## Purpose

Lets host code write a string into the 80×24 text page with a foreground and background color, wrapping at the end of a row.

## Requirements

### Requirement: Color packs 16 foreground and 16 background
A color byte MUST store foreground in bits 7–4 and background in bits 3–0. Foreground or background outside 0–15 MUST throw without writing memory.

#### Scenario: Pack yellow on blue
- **WHEN** foreground 14 and background 1 are packed
- **THEN** the color byte is `$E1`

#### Scenario: Foreground 16 is rejected
- **GIVEN** a reset processor
- **WHEN** a string write uses foreground 16
- **THEN** the write fails
- **AND** text bank `$0400` is `$00`

### Requirement: writeString stores glyphs and wraps at column 80
`writeString` MUST write each character as an extended-ASCII glyph from a start row and column, using one packed color for every cell. At column 80 it MUST continue at column 0 of the next row. Characters that would pass row 23 column 79 MUST throw and MUST NOT change memory.

#### Scenario: Wrap to the next row
- **GIVEN** a reset processor
- **WHEN** `"AB"` is written at row 0 column 79 with foreground 7 and background 0
- **THEN** text bank `$044F` is `$41`
- **AND** text bank `$0BCF` is `$70`
- **AND** text bank `$0450` is `$42`

#### Scenario: Overflow of the page is rejected
- **GIVEN** a reset processor
- **AND** text bank `$0B80` is `$AA`
- **AND** text bank `$1300` is `$AA`
- **WHEN** `"AB"` is written at row 23 column 79
- **THEN** the write fails
- **AND** text bank `$0B7F` is `$00`
- **AND** text bank `$0B80` is `$AA`
- **AND** text bank `$1300` is `$AA`

#### Scenario: Last cell does not write past the page
- **GIVEN** a reset processor
- **AND** text bank `$0B80` is `$AA`
- **AND** text bank `$1300` is `$AA`
- **WHEN** `"Z"` is written at row 23 column 79
- **THEN** text bank `$0B7F` is `$5A`
- **AND** text bank `$0B80` is `$AA`
- **AND** text bank `$1300` is `$AA`

