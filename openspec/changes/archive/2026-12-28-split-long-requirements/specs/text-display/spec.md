# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: The color wheel follows the visible spectrum
The RGB table of `examples/wheel.asm` MUST follow the visible spectrum: it starts at violet (about 380 nm), passes through blue, cyan, green, yellow, and orange, and ends at red (about 700 nm) before wrapping to violet, rather than stepping RGB channels around the full hue circle.

#### Scenario: The wheel wraps
- **WHEN** `examples/wheel.asm` has shown the last row of its table, which is red
- **THEN** the next color is the first row, which is violet
