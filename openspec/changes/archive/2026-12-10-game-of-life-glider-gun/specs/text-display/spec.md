# Spec Delta

## ADDED Requirements

### Requirement: Game of Life example fills the text page
The repository MUST include `examples/life.asm` that CLS the 80×24 page, paints Game of Life with live `O` and health in the foreground nibble, BRKs between generations, and RTS when `$27` is set.

#### Scenario: Example names Life
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it contains the glyph `O`
- **AND** it contains `JSR $FFE7`
- **AND** it contains `BRK`
- **AND** it reads `$27`
