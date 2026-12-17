# Spec Delta

## MODIFIED Requirements

### Requirement: A program can draw frames with BRK
While a `/bin` or path program runs, each BRK MUST show the page, latch a pending key in `KEYLAT`, and continue after the BRK. A key the program leaves latched MUST be cleared before the next prompt.

#### Scenario: life runs until a key
- **GIVEN** the root `examples/`
- **WHEN** the operator enters `./life.asm`
- **THEN** generations draw and no prompt appears
- **WHEN** the operator presses a key
- **THEN** the shell prompt `/$ ` returns
