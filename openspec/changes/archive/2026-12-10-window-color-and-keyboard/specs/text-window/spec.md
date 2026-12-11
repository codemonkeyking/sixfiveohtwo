# Spec Delta

## MODIFIED Requirements

### Requirement: Window shows 80 by 24 glyph RAM
A text window MUST present 24 rows of 80 characters from glyph RAM `$0400`–`$0B7F`. Printable ASCII `$20`–`$7E` MUST appear as that character. Other glyph bytes MUST appear as `.`. Each cell MUST use foreground and background RGBA from color RAM `$D800`–`$DF7F` and palette `$E000`–`$E03F` (high nibble fg, low nibble bg).

#### Scenario: Letter at home
- **GIVEN** glyph `$0400` is `$41` and color `$D800` is `$17`
- **WHEN** the text window paints
- **THEN** row 0 column 0 is `A`
- **AND** that cell uses palette index 1 for foreground and index 7 for background

#### Scenario: Non-printable is a dot
- **GIVEN** glyph `$0400` is `$00`
- **WHEN** the text window paints
- **THEN** row 0 column 0 is `.`

## REMOVED Requirements

### Requirement: Window is green on black
**Reason**: Palette and color RAM now set per-cell colors.
**Migration**: Use the cell’s fg/bg RGBA from `$D800` and `$E000`.

## ADDED Requirements

### Requirement: Window keys fill the kernal latch
A printable ASCII key in the text window MUST become the same byte the keyboard device would store at `$27` with bit 7 set. Enter MUST be `$0D`. The window MUST NOT change the program counter.

#### Scenario: Digit from the window
- **WHEN** the text window receives `$31` with `$27` empty
- **THEN** `$27` is `$B1`
- **AND** PC is unchanged

#### Scenario: Enter is return
- **WHEN** the text window receives Enter with `$27` empty
- **THEN** `$27` is `$8D`
