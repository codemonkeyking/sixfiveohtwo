## MODIFIED Requirements

### Requirement: Window shows 80 by 24 glyph RAM
A text window MUST present 24 rows of 80 characters from text bank glyphs `$0400`–`$0B7F`. Printable ASCII `$20`–`$7E` MUST appear as that character. Other glyph bytes MUST appear as `.`. Each cell MUST use foreground and background RGBA from text bank colors `$0B80`–`$12FF` and palette `$1300`–`$16FF` (high nibble fg, low nibble bg).

#### Scenario: Letter at home
- **GIVEN** text bank glyph `$0400` is `$41` and text bank color `$0B80` is `$17`
- **WHEN** the text window paints
- **THEN** row 0 column 0 is `A`
- **AND** that cell uses palette index 1 for foreground and index 7 for background

#### Scenario: Non-printable is a dot
- **GIVEN** text bank glyph `$0400` is `$00`
- **WHEN** the text window paints
- **THEN** row 0 column 0 is `.`

### Requirement: Bitmap mode shows the 320 by 200 aux plane
When `$28` is `$01`, the window MUST present 320×200 pixels from the shown hires bank: bank 2 when PAGE2 is off and bank 3 when it is on. Each byte MUST select RGBA at text bank `$1300 + (index × 4)`. It MUST NOT show the 80×24 glyph grid while `$28` is `$01`.

#### Scenario: Indexed pixel at origin
- **GIVEN** `$28` is `$01` and PAGE2 is off
- **AND** bank 2 offset 0 is `$02`
- **WHEN** the window paints
- **THEN** pixel (0,0) uses palette index 2

#### Scenario: Page 2 is shown
- **GIVEN** `$28` is `$01` and PAGE2 is on
- **AND** bank 2 offset 0 is `$02` and bank 3 offset 0 is `$04`
- **WHEN** the window paints
- **THEN** pixel (0,0) uses palette index 4
