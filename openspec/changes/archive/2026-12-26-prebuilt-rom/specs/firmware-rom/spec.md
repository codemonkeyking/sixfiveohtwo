# Spec Delta

## ADDED Requirements

### Requirement: The ROM is a committed image
A created computer MUST have the 12,288 bytes of `rom/rom.bin` at `$D000`–`$FFFF`, and nothing of the ROM below. That file MUST equal what the host assembler makes of `rom/kernal.asm`, `rom/monitor.asm`, `rom/shell.asm` and `rom/monext.asm`, and what `asm` makes of them in the machine, with `$00` where none of them writes. `make tools` MUST bring it up to date.

#### Scenario: An edit of a source
- **GIVEN** an edit to `rom/kernal.asm` that changes a byte
- **WHEN** the tests run
- **THEN** they fail and name `make tools`
- **AND** they pass after `make tools`

#### Scenario: No assembler at the start
- **WHEN** a computer is created
- **THEN** no source is assembled, and creating it cannot fail
