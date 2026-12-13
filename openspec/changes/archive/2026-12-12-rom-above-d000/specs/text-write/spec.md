## MODIFIED Requirements

### Requirement: writeString stores glyphs and wraps at column 80
`writeString` MUST write each character as an extended-ASCII glyph from a start row and column, using one packed color for every cell. At column 80 it MUST continue at column 0 of the next row. Characters that would pass row 23 column 79 MUST throw and MUST NOT change memory.

#### Scenario: Wrap to the next row
- **GIVEN** a reset processor
- **WHEN** `"AB"` is written at row 0 column 79 with foreground 7 and background 0
- **THEN** memory `$044F` is `$41`
- **AND** memory `$0BCF` is `$70`
- **AND** memory `$0450` is `$42`

#### Scenario: Overflow of the page is rejected
- **GIVEN** a reset processor
- **AND** memory `$0B80` is `$AA`
- **AND** memory `$1300` is `$AA`
- **WHEN** `"AB"` is written at row 23 column 79
- **THEN** the write fails
- **AND** memory `$0B7F` is `$00`
- **AND** memory `$0B80` is `$AA`
- **AND** memory `$1300` is `$AA`

#### Scenario: Last cell does not write past the page
- **GIVEN** a reset processor
- **AND** memory `$0B80` is `$AA`
- **AND** memory `$1300` is `$AA`
- **WHEN** `"Z"` is written at row 23 column 79
- **THEN** memory `$0B7F` is `$5A`
- **AND** memory `$0B80` is `$AA`
- **AND** memory `$1300` is `$AA`
