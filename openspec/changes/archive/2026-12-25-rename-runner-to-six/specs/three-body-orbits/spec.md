# Spec Delta

## MODIFIED Requirements

### Requirement: Orbits yields the host each frame and restores text
After each frame the program MUST BRK. When KEYLAT is non-zero it MUST JSR TEXT then RTS so `six` can exit.

#### Scenario: KEYLAT ends the demo
- **GIVEN** a computer with kernal loaded
- **AND** `examples/orbits.asm` is in the frame loop
- **WHEN** KEYLAT is non-zero at the BRK
- **THEN** `$28` is `$00` after TEXT
- **AND** the program returns
