## MODIFIED Requirements

### Requirement: Life uses B3/S23 on 80 by 24
`examples/life.asm` MUST load at `$0800` and MUST write the screen through the text bank window. Each generation MUST apply Conway B3/S23 on a 50×23 Life region in glyph columns 0–49, rows 1–23. Row 0 and cells outside that region MUST count as dead. The program MUST NOT wrap neighbors at the Life edges.

#### Scenario: Source origin and rules
- **WHEN** a reader opens `examples/life.asm`
- **THEN** it sets origin `$0800`
- **AND** it updates live cells from the eight orthogonal and diagonal neighbors without wrapping columns or rows
- **AND** it does not treat column 50, the rules panel, or row 0 as live neighbors
