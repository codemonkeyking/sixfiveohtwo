# text-window Specification

## Purpose

Gives operators a host window that shows 80×24 glyph RAM as monospaced text in green on black, without using color RAM or the palette yet.

## Requirements

### Requirement: Window shows 80 by 24 glyph RAM
A text window MUST present 24 rows of 80 characters from glyph RAM `$0400`–`$0B7F`. Printable ASCII `$20`–`$7E` MUST appear as that character. Other glyph bytes MUST appear as `.`. Color RAM `$D800`–`$DF7F` and palette `$E000`–`$E03F` MUST NOT change the window picture.

#### Scenario: Letter at home
- **GIVEN** glyph `$0400` is `$41` and color `$D800` is `$17`
- **WHEN** the text window paints
- **THEN** row 0 column 0 is `A`
- **AND** the picture does not use the color nibble for that cell

#### Scenario: Non-printable is a dot
- **GIVEN** glyph `$0400` is `$00`
- **WHEN** the text window paints
- **THEN** row 0 column 0 is `.`

### Requirement: Window is green on black
Every cell in the text window MUST use a green foreground on a black background.

#### Scenario: Phosphor colors
- **WHEN** the text window paints
- **THEN** foreground is green
- **AND** background is black
