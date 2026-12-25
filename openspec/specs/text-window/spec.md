# text-window Specification

## Purpose

Gives operators a host window that shows 80×24 glyph RAM as monospaced text colored from color RAM and the palette, and that feeds RDKEY from window keys.

## Requirements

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

### Requirement: The window title follows the loaded file
The text window MUST open titled `sixfiveohtwo`. When a file assembles through `six file.asm`, or the shell loads or runs a program, the title MUST become `sixfiveohtwo - <name>`, where `<name>` is the file's base name without its extension. With several files given to `six`, the first file MUST name the window. The title MUST stay until another file is loaded or run. A file that does not load MUST leave the title unchanged.

#### Scenario: A shell program names the window
- **GIVEN** a shell session in the text window with root `examples/`
- **WHEN** the operator enters `./hello.asm`
- **THEN** the window title is `sixfiveohtwo - hello`

#### Scenario: A failed load keeps the title
- **GIVEN** a shell session in the text window titled `sixfiveohtwo - hello`
- **WHEN** the operator enters `./bad.asm` and it does not assemble
- **THEN** the window title is still `sixfiveohtwo - hello`

#### Scenario: `six` names the window from the first file
- **WHEN** `six examples/orbits.asm` opens the text window
- **THEN** the window title is `sixfiveohtwo - orbits`

### Requirement: Home and End are keys
The window and a terminal MUST send Home as `$01` and End as `$05`. In the window Ctrl+A and Ctrl+E MUST send the same bytes.

#### Scenario: Home
- **WHEN** the operator presses Home at the shell prompt
- **THEN** the program that reads keys gets `$01`
