# game-of-life Specification

## Purpose

Runs Conway’s Game of Life on the 80×24 text page from 6502 code, starting from a Gosper glider gun, with live cells drawn as `O` and foreground color showing each cell’s health.

## Requirements

### Requirement: Life uses B3/S23 on 80 by 24
`examples/life.asm` MUST load at `$0C00`. Each generation MUST apply Conway B3/S23 on the 80×24 glyph page. Cells off the page MUST count as dead. The program MUST NOT wrap neighbors at the edges.

#### Scenario: Source origin and rules
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it sets origin `$0C00`
- **AND** it updates live cells from the eight orthogonal and diagonal neighbors without wrapping columns or rows

### Requirement: Seed is a Gosper glider gun of O
The first painted generation MUST place a Gosper glider gun of live `O` cells on the 80×24 page. Every dead cell MUST be space (`$20`).

#### Scenario: Gun seed uses O
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it contains the glyph `O`
- **AND** it contains a Gosper glider gun seed
- **AND** dead cells are written as space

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
