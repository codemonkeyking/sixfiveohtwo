# firmware-rom Specification

## Purpose

The created computer's I/O page at `$D000`–`$D0FF`, read-only ROM from `$D100`, the monitor extension's place in it, and the loaders that refuse to write firmware.

## Requirements

### Requirement: The I/O page holds the soft switches
`$0800`–`$09FF` MUST be the I/O page. Stores to `$0802`/`$0803` (RAMRD off/on), `$0804`/`$0805` (RAMWRT off/on), and `$0854`/`$0855` (PAGE2 off/on) MUST set those switches. Loads from `$0813`, `$0814`, and `$081C` MUST return `$80` when RAMRD, RAMWRT, or PAGE2 is on and `$00` when it is off. Loads MUST NOT change a switch. Stores to other I/O-page addresses MUST change nothing. Registers MUST keep the low byte they had at `$D000`: `$0870` holds `BANKSEL` and `$0880`–`$088B` the memory manager. `$C000`–`$C0FF` MUST be ordinary RAM.

#### Scenario: RAMWRT through the I/O page
- **GIVEN** a computer
- **WHEN** a program stores to `$0805` and then stores `$AA` at `$2000`
- **THEN** bank 2 offset 0 is `$AA`
- **AND** a load from `$0814` returns `$80`

#### Scenario: Reading a switch does not flip it
- **GIVEN** a computer with PAGE2 off
- **WHEN** a program loads from `$0855`
- **THEN** a load from `$081C` returns `$00`

#### Scenario: $C000 is RAM
- **GIVEN** a computer
- **WHEN** a program stores `$5A` at `$C005`
- **THEN** memory `$C005` is `$5A`
- **AND** RAMWRT is still off

### Requirement: Processor stores into ROM are ignored
On a created computer, a processor store to any address from `$D000` through `$FFFF` MUST leave memory unchanged and MUST otherwise complete like any store (cycles, flags, program counter). Stores below `$D000` MUST behave as before.

#### Scenario: A program stores into the monitor
- **GIVEN** a computer
- **AND** `$A000` holds `A9 00 8D 00 F0 8D FF CF 60` (`LDA #0`, `STA $F000`, `STA $CFFF`, `RTS`)
- **WHEN** the operator enters `G A000`
- **THEN** memory `$F000` is unchanged
- **AND** memory `$CFFF` is `$00`
- **AND** the program returned to the monitor

#### Scenario: A monitor deposit into ROM changes nothing
- **GIVEN** a computer
- **WHEN** the operator enters `D000: 00`
- **THEN** memory `$D000` is unchanged

### Requirement: The monitor extension sits at $D100
Creating a computer MUST place the monitor extension (opcode tables, disassembler, one-line assembler, `CLS`) at `$D000` with its jump table there, below the OS shell at `$D900`. No firmware image MUST occupy the I/O page `$0800`–`$09FF`.

#### Scenario: Extension above the I/O page
- **WHEN** a computer is created
- **THEN** memory `$D000` is a `JMP` opcode
- **AND** no firmware byte lies in `$0800`–`$09FF`

### Requirement: `six` refuses files that write the I/O page or ROM
`six file.asm` MUST fail with an error naming the first address in `$0800`–`$09FF` or from `$D000` through `$FFFF` that the file would write, MUST leave memory unchanged, and MUST NOT run anything. `L`, `A`, and `RUN` MUST refuse the same addresses.

#### Scenario: A file assembled at $F000
- **WHEN** `six` is given a file with origin `$F000`
- **THEN** it exits with an error naming `$F000`
- **AND** nothing ran

#### Scenario: A file assembled in the I/O page
- **WHEN** `six` is given a file with origin `$0870`
- **THEN** it exits with an error naming `$0870`
- **AND** memory is unchanged

### Requirement: Firmware does not write ROM while it runs
The kernal, the monitor, the monitor extension, and the OS shell MUST NOT store into `$D000`–`$FFFF` while they run. Their only stores into `$0800`–`$09FF` MUST be to defined register addresses. The ROM images are written only when the computer is created.

#### Scenario: A monitor session stores nothing into ROM
- **GIVEN** a computer whose stores are recorded
- **WHEN** the operator lists with `D`, assembles a line, runs `CLS`, uses every shell built-in, opens and quits `vi`, and a program calls CHROUT, SCROLL, CLS, SETPAL, and HPLOT
- **THEN** no recorded store is at or above `$D000`
- **AND** every recorded store in `$0800`–`$09FF` is a defined register address

### Requirement: The OS shell occupies the editor's former ROM
Creating a computer MUST place the OS syscall image at `$D900`, starting with its syscall jump table and ending below `$F000`. The image MUST hold the syscall stubs, the queue syscall, the image loader and a boot stub, and MUST NOT hold the prompt, the built-in commands, the pipeline parser or the line editor. There MUST be no firmware editor and no monitor `E` command.

#### Scenario: Shell image placement
- **WHEN** a computer is created
- **THEN** memory `$D900` is a `JMP` opcode
- **AND** the image ends below `$F000`

#### Scenario: The shell is not in ROM
- **WHEN** a computer is created
- **THEN** ROM holds no prompt text, no built-in command table and no pipeline parser

### Requirement: Shared ROM routines do not depend on the shell
A routine used by more than one ROM image MUST live in the kernal or the monitor image, at a fixed address that a test pins, and MUST NOT live in the shell. The monitor and its extension MUST run with no shell present.

#### Scenario: Shared entries are fixed and in the monitor
- **WHEN** the monitor image is assembled
- **THEN** each shared entry (`HEXHI` `$F7C0`, `HEXLO` `$F7C3`, `HEXVAL` `$F7C6`, `TOUPPER` `$F7C9`) is a `JMP` into `$F000`–`$F7EF`
- **AND** the extension and the shell name the same addresses

#### Scenario: The monitor does not reach the shell
- **WHEN** the monitor source is read
- **THEN** it holds no call or jump into the shell's `$D900` table

### Requirement: Compaction does not change firmware behavior
Every published entry address (syscall table, kernal jump table, `YIELD`, monitor entry) MUST keep its address and contract, except `$D870`, `$EA1C`, `$EF33` and `$FC20`, which are no longer entries, and every existing test MUST pass unchanged. The free ROM MUST NOT shrink, except by the bytes a change adds for new firmware routines, which MUST be recorded in the free-ROM test.

#### Scenario: Free ROM does not shrink
- **WHEN** the four images are assembled
- **THEN** the bytes they use in `$D000`–`$FFFF` are no more than the free-ROM test records

### Requirement: The ROM holds nothing that only the shell and its commands use
The ROM MUST NOT hold the messages of the shell, or routines that only `/bin/sh` and the programs of `/bin` call to look up a message, lay out names in columns, print a number in eight columns or match a wildcard.

#### Scenario: The four routines are gone
- **WHEN** a computer is created
- **THEN** no firmware image writes the bytes at `$D870`, `$EA1C`, `$EF33` or `$FC20`
- **AND** `$D000`–`$FFFF` does not contain the text `misplaced wildcard`
