# Spec Delta

## MODIFIED Requirements

### Requirement: The mode is chosen by flag
`six -build host` MUST use the host assembler and compiler; `-build native` MUST use `run`. Without the flag, `-headless` MUST use host and an interactive `-root` MUST use native.

#### Scenario: Headless default
- **WHEN** `six -headless -root dir` runs a `.asm` program
- **THEN** the host assembler builds it
