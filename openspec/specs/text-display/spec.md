# text-display Specification

## Purpose

Turns the 80×24 packed text page into a 24-line terminal picture with 16 foreground and 16 background colors so a reader can see what host writers stored.

## Requirements

### Requirement: Display formats 24 lines of 80 glyphs
Formatting the text page MUST return 24 lines of 80 characters, joined by newlines. Printable ASCII `$20`–`$7E` MUST appear as that character. Other glyphs MUST appear as `.`. Each cell MUST look up its fg and bg nibbles in the `$E000` RGBA table and emit truecolor ANSI SGR from those RGB bytes. Formatting MUST NOT change processor memory or registers.

#### Scenario: A written letter is visible
- **GIVEN** a reset processor
- **AND** `"Hi"` is written at row 0 column 0 with foreground 7 and background 0
- **WHEN** the text page is formatted
- **THEN** the first two characters of the first line are `Hi`
- **AND** the formatted text has 24 lines
- **AND** the accumulator is `$00`

### Requirement: Lorem example writes colored body text
The repository MUST include a runnable example that writes the Lorem Ipsum paragraph into the text page until every cell is filled, using a different foreground/background palette per copy, cycling foregrounds only on the black-background copy, then prints the formatted page.

#### Scenario: Example names Lorem
- **WHEN** a reader opens `examples/lorem.js`
- **THEN** it writes Lorem Ipsum until the 80×24 page is full, with distinct palettes and per-glyph foregrounds only when the background is black
