# Spec Delta

## MODIFIED Requirements

### Requirement: README lists monitor commands
The README MUST name the monitor prompt and the main commands: examine, deposit, assemble, registers, GO, save, load, disassemble, and quit. It MUST say that a successful assemble stays in line-entry at the next address until an empty line.

#### Scenario: Command list
- **WHEN** a reader looks for how to use the `*` prompt
- **THEN** the README lists examine, deposit, assemble, registers, GO, save, load, disassemble, and quit
- **AND** the README says assemble continues at the next address
