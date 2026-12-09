# Spec Delta

## ADDED Requirements

### Requirement: Tic-tac-toe example plays on the text page
The repository MUST include `examples/ttt.asm` that CLS/PLOT/CHROUT a 3×3 board, JSRs `$FD0C` for keys, and JSRs `$FFE4` when the computer picks among empty cells.

#### Scenario: Example names the board and RDKEY
- **WHEN** a reader opens `examples/ttt.asm`
- **THEN** it contains `JSR $FD0C`
- **AND** it contains `JSR $FFE4`
- **AND** it contains the glyphs `X` and `O`
