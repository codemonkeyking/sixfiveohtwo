## MODIFIED Requirements

### Requirement: Display formats 24 lines of 80 glyphs
Formatting the text page MUST return 24 lines of 80 characters, joined by newlines. Printable ASCII `$20`–`$7E` MUST appear as that character. Other glyphs MUST appear as `.`. Each cell MUST look up its fg and bg nibbles in the RGBA table at text bank `$1300` and emit truecolor ANSI SGR from those RGB bytes. Formatting MUST NOT change processor memory or registers.

#### Scenario: A written letter is visible
- **GIVEN** a reset processor
- **AND** `"Hi"` is written at row 0 column 0 with foreground 7 and background 0
- **WHEN** the text page is formatted
- **THEN** the first two characters of the first line are `Hi`
- **AND** the formatted text has 24 lines
- **AND** the accumulator is `$00`
