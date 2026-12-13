# text-window Specification

## Purpose

Gives operators a host window that shows 80×24 glyph RAM as monospaced text colored from color RAM and the palette, and that feeds RDKEY from window keys.

## Requirements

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

### Requirement: Bitmap mode shows the 320 by 200 aux plane
When `$28` is `$01`, the window MUST present 320×200 pixels from the aux bank. Each byte MUST select RGBA at `$E000 + (index × 4)`. It MUST NOT show the 80×24 glyph grid while `$28` is `$01`.

#### Scenario: Indexed pixel at origin
- **GIVEN** `$28` is `$01`
- **AND** aux offset 0 is `$02`
- **WHEN** the window paints
- **THEN** pixel (0,0) uses palette index 2

### Requirement: Window keys fill the kernal latch
A printable ASCII key in the text window MUST become the same byte the keyboard device would store at `$27` with bit 7 set. Enter MUST be `$0D`. The window MUST NOT change the program counter.

#### Scenario: Digit from the window
- **WHEN** the text window receives `$31` with `$27` empty
- **THEN** `$27` is `$B1`
- **AND** PC is unchanged

#### Scenario: Enter is return
- **WHEN** the text window receives Enter with `$27` empty
- **THEN** `$27` is `$8D`

### Requirement: Editing keys become key bytes
The text window MUST send Escape as `$1B`, Backspace as `$7F`, Left as `$08`, Right as `$15`, Up as `$10`, and Down as `$0E`, the same bytes a terminal session produces for those keys. It MUST NOT change the program counter.

#### Scenario: Escape from the window
- **WHEN** the text window receives Escape with `$27` empty
- **THEN** `$27` is `$9B`

#### Scenario: Down arrow from the window
- **WHEN** the text window receives Down with `$27` empty
- **THEN** `$27` is `$8E`
