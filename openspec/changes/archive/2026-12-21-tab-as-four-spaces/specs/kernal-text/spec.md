# Spec Delta

## MODIFIED Requirements

### Requirement: COUT moves the cursor on Return and Backspace
JSR to `$FDED` with A = `$0D` MUST set the column `$24` to 0 and move to the next row, scrolling the page and staying on row 23 when the row is 23 or more. A = `$08` MUST move back one column, or to column 79 of the row above at column 0, and stay at row 0 column 0. A = `$09` MUST write 1 to 4 spaces via CHROUT, advancing the cursor to the next column that is a multiple of 4; at column 0 it MUST write 4 spaces. None of these three bytes MUST be written as a glyph, and A MUST be kept. Any other byte MUST behave as CHROUT. CHROUT at `$FFD2` MUST still write `$0D`, `$08`, and `$09` as glyphs. When output is redirected, COUT MUST send `$09` to the output file without expansion, as it already does for `$0D` and `$08`.

#### Scenario: Return starts the next row
- **GIVEN** the cursor at column 0 row 0
- **WHEN** COUT writes `A`, `B`, `$0D`, `C`
- **THEN** row 0 holds `AB`, row 1 column 0 holds `C`, and the cursor is at column 1 row 1

#### Scenario: Return on the bottom row scrolls
- **GIVEN** the cursor on row 23 after writing `Z`
- **WHEN** COUT writes `$0D`
- **THEN** `Z` is on row 22 and the cursor is at column 0 row 23

#### Scenario: Backspace at column 0
- **GIVEN** the cursor at column 0 row 3
- **WHEN** COUT writes `$08`
- **THEN** the cursor is at column 79 row 2

#### Scenario: Tab at column 0 writes 4 spaces
- **GIVEN** a computer
- **AND** the cursor at column 0 row 0
- **AND** packed color `$26` is `$F0`
- **WHEN** COUT writes `$09`
- **THEN** columns 0–3 of row 0 hold `$20`
- **AND** the cursor is at column 4 row 0
- **AND** A is `$09`

#### Scenario: Tab at column 1 writes 3 spaces
- **GIVEN** a computer
- **AND** the cursor at column 1 row 0
- **WHEN** COUT writes `$09`
- **THEN** columns 1–3 of row 0 hold `$20`
- **AND** the cursor is at column 4 row 0

#### Scenario: Tab at column 3 writes 1 space
- **GIVEN** a computer
- **AND** the cursor at column 3 row 0
- **WHEN** COUT writes `$09`
- **THEN** column 3 of row 0 holds `$20`
- **AND** the cursor is at column 4 row 0

#### Scenario: Tab near end of row wraps
- **GIVEN** a computer
- **AND** the cursor at column 79 row 0
- **WHEN** COUT writes `$09`
- **THEN** column 79 of row 0 holds `$20`
- **AND** the cursor is at column 0 row 1

#### Scenario: Tab does not expand when output is redirected
- **GIVEN** output is redirected to a file
- **WHEN** COUT writes `$09`
- **THEN** the byte `$09` is written to the output file
