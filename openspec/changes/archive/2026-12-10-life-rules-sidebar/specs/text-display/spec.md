# Spec Delta

## MODIFIED Requirements

### Requirement: Game of Life example fills the text page
The repository MUST include `examples/life.asm` that CLS the 80×24 page, paints Game of Life on a 50×23 region with live `O` and health in the foreground nibble, paints a `|` splitter and a 26-column rules panel, BRKs between generations, and RTS when `$27` is set.

#### Scenario: Example names Life
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it contains the glyph `O`
- **AND** it contains `JSR $FFE7`
- **AND** it contains `BRK`
- **AND** it reads `$27`
- **AND** it contains the glyph `|`
- **AND** it contains `Conway's Game of Life`
