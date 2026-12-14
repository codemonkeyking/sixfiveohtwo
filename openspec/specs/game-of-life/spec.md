# game-of-life Specification

## Purpose

Runs Conway’s Game of Life on the 80×24 text page from 6502 code, starting from a Gosper glider gun, with live cells drawn as `O` and foreground color showing each cell’s health.

## Requirements

### Requirement: Life uses B3/S23 on 80 by 24
`examples/life.asm` MUST load at `$0800` and MUST write the screen through the text bank window. Each generation MUST apply Conway B3/S23 on a 50×23 Life region in glyph columns 0–49, rows 1–23. Row 0 and cells outside that region MUST count as dead. The program MUST NOT wrap neighbors at the Life edges.

#### Scenario: Source origin and rules
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it sets origin `$0800`
- **AND** it updates live cells from the eight orthogonal and diagonal neighbors without wrapping columns or rows
- **AND** it does not treat column 50, the rules panel, or row 0 as live neighbors

### Requirement: Seed is a Gosper glider gun of O
The first painted generation MUST place a Gosper glider gun of live `O` cells on the 50×23 Life region (rows 1–23). Dead cells in that region MUST be space (`$20`).

#### Scenario: Gun seed uses O
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it contains the glyph `O`
- **AND** it contains a Gosper glider gun seed
- **AND** dead cells in the Life region are written as space

### Requirement: Foreground nibble is cell health
A live cell’s packed color MUST use a foreground nibble equal to how many consecutive generations that cell has been alive, capped at 15. Background MUST stay slot 0. A newborn live cell MUST use foreground 1. Dead cells MUST use packed color `$00`.

#### Scenario: Health maps to foreground
- **WHEN** a cell stays live across generations
- **THEN** its foreground nibble increases until 15
- **AND** a newly born cell uses foreground 1
- **AND** a dead cell uses packed color `$00`

### Requirement: BRK frames until a key
After each painted generation the program MUST BRK, then RTS when `$27` is set. While `$27` is clear it MUST compute and paint the next generation.

#### Scenario: Key ends the run
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it contains `BRK`
- **AND** it reads `$27` and RTS when that latch is set

### Requirement: Splitter at column 50
Every row of the 80×24 page MUST show `|` in column 50 and a space in column 51. Life MUST NOT overwrite those columns after they are painted.

#### Scenario: Pipe splits the page
- **WHEN** a generation is painted
- **THEN** glyph column 50 is `|` on all 24 rows
- **AND** glyph column 51 is space

### Requirement: Rules panel is 26 by 24
Columns 52–77 MUST hold a static 26×24 panel: row 0 is `Conway's Game of Life`, row 1 is blank, then the ConwayLife.com B3/S23 rules word-wrapped to at most 26 characters per line, then a description of live-cell colors (health from dim green to bright yellow). Columns 78–79 MUST stay unused (space). The splitter and panel MUST use packed color `$80` (bright green on slot 0). Life MUST NOT overwrite the panel.

#### Scenario: Title then wrapped rules
- **WHEN** a generation is painted
- **THEN** columns 52–73 of row 0 are `Conway's Game of Life`
- **AND** row 1 columns 52–77 are spaces
- **AND** later panel rows wrap the four underpopulation, overpopulation, survival, and birth rules at 26 columns
- **AND** remaining panel rows describe dim-green-to-bright-yellow health color
- **AND** the splitter and panel use packed color `$80`

### Requirement: Exit banner on row 0
Row 0 of the 50-column Life region MUST show `press any key to exit` centered in columns 0–49 (starting at column 14). The banner MUST use packed color `$80` and MUST be restored after each blit.

#### Scenario: Centered exit hint
- **WHEN** a generation is painted
- **THEN** glyph columns 14–34 of row 0 are `press any key to exit`
