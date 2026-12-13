## ADDED Requirements

### Requirement: COUT moves the cursor on Return and Backspace
JSR to `$FDED` with A = `$0D` MUST set the column `$24` to 0 and move to the next row, scrolling the page and staying on row 23 when the row is 23 or more. A = `$08` MUST move back one column, or to column 79 of the row above at column 0, and stay at row 0 column 0. Neither byte MUST be written as a glyph, and A MUST be kept. Any other byte MUST behave as CHROUT. CHROUT at `$FFD2` MUST still write `$0D` and `$08` as glyphs.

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
