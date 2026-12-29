# text-display Specification

## Purpose

Turns the 80×24 packed text page into a 24-line terminal picture with 16 foreground and 16 background colors so a reader can see what host writers stored.

## Requirements

### Requirement: Display formats 24 lines of 80 glyphs
Formatting the text page MUST return 24 lines of 80 characters, joined by newlines. Printable ASCII `$20`–`$7E` MUST appear as that character. Other glyphs MUST appear as `.`. Each cell MUST look up its fg and bg nibbles in the RGBA table at text bank `$1300` and emit truecolor ANSI SGR from those RGB bytes. Formatting MUST NOT change processor memory or registers.

#### Scenario: A written letter is visible
- **GIVEN** a reset processor
- **AND** `"Hi"` is written at row 0 column 0 with foreground 7 and background 0
- **WHEN** the text page is formatted
- **THEN** the first two characters of the first line are `Hi`
- **AND** the formatted text has 24 lines
- **AND** the accumulator is `$00`

### Requirement: Lorem example writes colored body text
The repository MUST include a runnable example that assembles 6502 source, loads kernal text, fills the text page with Lorem Ipsum (distinct palettes per copy, per-glyph foregrounds only on black background) via CHROUT, then prints the formatted page.

#### Scenario: Example names Lorem
- **WHEN** a reader opens `examples/lorem.asm`
- **THEN** it contains Lorem Ipsum and JSR to the kernal glyph routine

### Requirement: RSCROLL example moves numbered rows down
The repository MUST include a runnable example that CLS, writes numbered rows, JSRs `$FFD5` with BRK between frames, and reprints the formatted page.

#### Scenario: Example names RSCROLL
- **WHEN** a reader opens `examples/rscroll.asm`
- **THEN** it contains `JSR $FFD5`

### Requirement: Tic-tac-toe example plays on the text page
The repository MUST include `examples/ttt.asm` that CLS/PLOT/CHROUT a 3×3 board, JSRs `$FD0C` for keys, and JSRs `$FFE4` when the computer picks among empty cells.

#### Scenario: Example names the board and RDKEY
- **WHEN** a reader opens `examples/ttt.asm`
- **THEN** it contains `JSR $FD0C`
- **AND** it contains `JSR $FFE4`
- **AND** it contains the glyphs `X` and `O`

### Requirement: Hello example centers the greeting
`examples/hello-world.asm` MUST, after scrolling Lorem off, JSR `$FFED` with column 33 and row 11, write `Hello, World!` via CHROUT, then JSR `$FFD5` twelve times so the greeting sits on row 23.

#### Scenario: Hello source plots then greets
- **WHEN** a reader opens `examples/hello-world.asm`
- **THEN** it contains `JSR $FFED` and `Hello, World!`
- **AND** it loads X with 33 and Y with 11 before that JSR
- **AND** it contains `JSR $FFD5`

### Requirement: Color-wheel example fills one slot then SETPALs
The repository MUST include `examples/wheel.asm` that fills glyph and color RAM so every cell uses palette slot 0 for both foreground and background, then JSRs `$FFDE` through a looping RGB table for that slot, BRKs between steps, and RTS when `$27` is set.

#### Scenario: Example names SETPAL and the fill
- **WHEN** a reader opens `examples/wheel.asm`
- **THEN** it contains `JSR $FFDE`
- **AND** it stores packed color `$00` before filling the page
- **AND** it reads `$27` before RTS

#### Scenario: Table runs violet to red
- **WHEN** `examples/wheel.asm` is assembled
- **THEN** the first wheel row is violet
- **AND** each row's hue is at or below the previous row's
- **AND** the last wheel row is red

### Requirement: Game of Life example fills the text page
The repository MUST include `examples/life.asm` that CLS the 80×24 page, paints Game of Life on a 50×23 region with live `O` and health in the foreground nibble, paints a `|` splitter and a 26-column rules panel, BRKs between generations, and RTS when `$27` is set.

#### Scenario: Example names Life
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it contains the glyph `O`
- **AND** it contains `KCLS = $FFE7`
- **AND** it contains `BRK`
- **AND** it reads `$27`
- **AND** it contains the glyph `|`
- **AND** it contains `Conway's Game of Life`

### Requirement: The color wheel follows the visible spectrum
The RGB table of `examples/wheel.asm` MUST follow the visible spectrum: it starts at violet (about 380 nm), passes through blue, cyan, green, yellow, and orange, and ends at red (about 700 nm) before wrapping to violet, rather than stepping RGB channels around the full hue circle.

#### Scenario: The wheel wraps
- **WHEN** `examples/wheel.asm` has shown the last row of its table, which is red
- **THEN** the next color is the first row, which is violet
