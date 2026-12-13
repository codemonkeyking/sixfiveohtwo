## MODIFIED Requirements

### Requirement: The monitor extension sits at $D100
Creating a computer MUST place the monitor extension (opcode tables, disassembler, one-line assembler, `CLS`) at `$D100` with its jump table there, below the OS shell at `$DA00`. No firmware image MUST occupy the I/O page `$D000`–`$D0FF`.

#### Scenario: Extension above the I/O page
- **WHEN** a computer is created
- **THEN** memory `$D100` is a `JMP` opcode
- **AND** no firmware byte lies in `$D000`–`$D0FF`

### Requirement: Firmware does not write ROM while it runs
The kernal, the monitor, the monitor extension, and the OS shell MUST NOT store into `$D100`–`$FFFF` while they run. Their only stores into `$D000`–`$D0FF` MUST be to the soft-switch addresses. The ROM images are written only when the computer is created.

#### Scenario: A monitor session stores nothing into ROM
- **GIVEN** a computer whose stores are recorded
- **WHEN** the operator lists with `D`, assembles a line, runs `CLS`, uses every shell built-in, opens and quits `vi`, and a program calls CHROUT, SCROLL, CLS, SETPAL, and HPLOT
- **THEN** no recorded store is at or above `$D100`
- **AND** every recorded store in `$D000`–`$D0FF` is a soft-switch address

## ADDED Requirements

### Requirement: The OS shell occupies the editor's former ROM
Creating a computer MUST place the OS shell image at `$DA00`, starting with its syscall jump table and ending below `$F000`. There MUST be no firmware editor and no monitor `E` command.

#### Scenario: Shell image placement
- **WHEN** a computer is created
- **THEN** memory `$DA00` is a `JMP` opcode
- **AND** the shell image ends below `$F000`
