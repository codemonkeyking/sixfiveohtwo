# Spec Delta

## ADDED Requirements

### Requirement: Color-wheel example fills one slot then SETPALs
The repository MUST include `examples/wheel.asm` that fills glyph and color RAM so every cell uses palette slot 0 for both foreground and background, then JSRs `$FFDE` through a looping RGB table for that slot, BRKs between steps, and RTS when `$27` is set.

#### Scenario: Example names SETPAL and the fill
- **WHEN** a reader opens `examples/wheel.asm`
- **THEN** it contains `JSR $FFDE`
- **AND** it stores packed color `$00` before filling the page
- **AND** it reads `$27` before RTS
