# firmware-rom Specification

## Purpose

The created computer's I/O page at `$D000`–`$D0FF`, read-only ROM from `$D100`, the monitor extension's place in it, and the loaders that refuse to write firmware.

## Requirements

### Requirement: The I/O page holds the soft switches
`$D000`–`$D0FF` MUST be the I/O page. Stores to `$D002`/`$D003` (RAMRD off/on), `$D004`/`$D005` (RAMWRT off/on), and `$D054`/`$D055` (PAGE2 off/on) MUST set those switches. Loads from `$D013`, `$D014`, and `$D01C` MUST return `$80` when RAMRD, RAMWRT, or PAGE2 is on and `$00` when it is off. Loads MUST NOT change a switch. Stores to other I/O-page addresses MUST change nothing. `$D070` holds `BANKSEL` and `$D080`–`$D08A` the memory manager. `$C000`–`$C0FF` MUST be ordinary RAM.

#### Scenario: RAMWRT through the I/O page
- **GIVEN** a computer
- **WHEN** a program stores to `$D005` and then stores `$AA` at `$2000`
- **THEN** bank 2 offset 0 is `$AA`
- **AND** a load from `$D014` returns `$80`

#### Scenario: Reading a switch does not flip it
- **GIVEN** a computer with PAGE2 off
- **WHEN** a program loads from `$D055`
- **THEN** a load from `$D01C` returns `$00`

#### Scenario: $C000 is RAM
- **GIVEN** a computer
- **WHEN** a program stores `$5A` at `$C005`
- **THEN** memory `$C005` is `$5A`
- **AND** RAMWRT is still off

### Requirement: Processor stores into ROM are ignored
On a created computer, a processor store to any address from `$D100` through `$FFFF` MUST leave memory unchanged and MUST otherwise complete like any store (cycles, flags, program counter). Stores below `$D000` MUST behave as before.

#### Scenario: A program stores into the monitor
- **GIVEN** a computer
- **AND** `$A000` holds `A9 00 8D 00 F0 8D FF CF 60` (`LDA #0`, `STA $F000`, `STA $CFFF`, `RTS`)
- **WHEN** the operator enters `G A000`
- **THEN** memory `$F000` is unchanged
- **AND** memory `$CFFF` is `$00`
- **AND** the program returned to the monitor

#### Scenario: A monitor deposit into ROM changes nothing
- **GIVEN** a computer
- **WHEN** the operator enters `D100: 00`
- **THEN** memory `$D100` is unchanged

### Requirement: The monitor extension sits at $D100
Creating a computer MUST place the monitor extension (opcode tables, disassembler, one-line assembler, `CLS`) at `$D100` with its jump table there, below the OS shell at `$DA00`. No firmware image MUST occupy the I/O page `$D000`–`$D0FF`.

#### Scenario: Extension above the I/O page
- **WHEN** a computer is created
- **THEN** memory `$D100` is a `JMP` opcode
- **AND** no firmware byte lies in `$D000`–`$D0FF`

### Requirement: L refuses to load into the I/O page or ROM
`L addr path` MUST reject a file that would write any byte from `$D000` through `$FFFF`, wrapping included. It MUST print an error naming the first such address and MUST leave memory unchanged.

#### Scenario: Load runs into the I/O page
- **GIVEN** the file `two.bin` holds `$11 $22`
- **WHEN** the operator enters `L CFFF two.bin`
- **THEN** the monitor reports `load writes firmware at $D000`
- **AND** memory `$CFFF` is unchanged

### Requirement: go65 refuses files that write the I/O page or ROM
`go65 file.asm` MUST fail with an error naming the first address from `$D000` through `$FFFF` that the file would write, MUST leave memory unchanged, and MUST NOT run anything.

#### Scenario: A file assembled at $F000
- **WHEN** `go65` is given a file with origin `$F000`
- **THEN** it exits with an error naming `$F000`
- **AND** nothing ran

### Requirement: Firmware does not write ROM while it runs
The kernal, the monitor, the monitor extension, and the OS shell MUST NOT store into `$D100`–`$FFFF` while they run. Their only stores into `$D000`–`$D0FF` MUST be to the soft-switch addresses. The ROM images are written only when the computer is created.

#### Scenario: A monitor session stores nothing into ROM
- **GIVEN** a computer whose stores are recorded
- **WHEN** the operator lists with `D`, assembles a line, runs `CLS`, uses every shell built-in, opens and quits `vi`, and a program calls CHROUT, SCROLL, CLS, SETPAL, and HPLOT
- **THEN** no recorded store is at or above `$D100`
- **AND** every recorded store in `$D000`–`$D0FF` is a soft-switch address

### Requirement: The OS shell occupies the editor's former ROM
Creating a computer MUST place the OS shell image at `$DA00`, starting with its syscall jump table and ending below `$F000`. There MUST be no firmware editor and no monitor `E` command.

#### Scenario: Shell image placement
- **WHEN** a computer is created
- **THEN** memory `$DA00` is a `JMP` opcode
- **AND** the shell image ends below `$F000`
