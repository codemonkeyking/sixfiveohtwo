## MODIFIED Requirements

### Requirement: Computer opens in the center as O
`examples/ttt.asm` MUST load at `$A000`. The human mark MUST be `X` and the computer mark MUST be `O`. Before the first RDKEY, the computer MUST occupy cell 5 (center) with `O`.

#### Scenario: Opening mark
- **GIVEN** a computer
- **AND** tic-tac-toe is loaded at `$A000`
- **WHEN** the program runs until RDKEY pause
- **THEN** the center cell shows `O`
- **AND** the program is waiting at `$FD0C`
