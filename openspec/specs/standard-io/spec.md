# standard-io Specification

## Purpose

The standard-I/O port at `$D0A0`–`$D0A2` lets the OS shell send any program's CHROUT and COUT output to a host file and feed RDKEY from one, with a hold bit that reaches the real screen and keyboard (ADR 0068).

## Requirements

### Requirement: The I/O page has a standard-I/O port
The I/O page MUST hold a standard-I/O port at `$D0A0`–`$D0A2`. Reading `$D0A0` MUST return bit 7 set while output is redirected and the hold bit is off, bit 6 set while input is redirected and the hold bit is off, and bit 0 set while the hold bit is on. Storing to `$D0A0` MUST set the hold bit from bit 0 and MUST NOT change the other bits. Without a mounted root, every bit MUST read 0 and stores to `$D0A1` MUST be ignored.

#### Scenario: Nothing is redirected at boot
- **WHEN** `go65 -root dir` boots
- **THEN** `$D0A0` reads `$00`

### Requirement: Redirected output goes to the file
While output is redirected and the hold bit is off, CHROUT and COUT MUST append each character to the output file instead of drawing it on the screen. Return (`$0D`) MUST be written as LF (`$0A`); every other byte MUST be written unchanged. The cursor, screen and color MUST NOT change. CLS, PLOT, SCROLL and the bitmap routines MUST still act on the screen.

#### Scenario: A program's output lands in a file
- **GIVEN** a `/bin` program that prints `hi` and Return with COUT
- **WHEN** its output is redirected to `out.txt`
- **THEN** the host file `out.txt` holds `hi` followed by LF
- **AND** the screen does not show `hi`

### Requirement: Redirected input comes from the file
While input is redirected and the hold bit is off, RDKEY MUST return the next byte of the input file instead of waiting for a key, with LF (`$0A`) returned as Return (`$0D`). At end of file, RDKEY MUST return Ctrl+D (`$04`) on every call. The key latch MUST NOT change.

#### Scenario: A program reads its input from a file
- **GIVEN** a host file `in.txt` holding `ab`
- **AND** a program that calls RDKEY three times
- **WHEN** its input is redirected from `in.txt`
- **THEN** RDKEY returns `a`, `b`, then `$04`

### Requirement: The hold bit reaches the real screen and keyboard
While the hold bit is on, CHROUT, COUT and RDKEY MUST use the screen and the keyboard even when output or input is redirected.

#### Scenario: Echo while recording
- **GIVEN** output is redirected to `n.txt`
- **WHEN** a program sets the hold bit and prints `x` with COUT
- **THEN** the screen shows `x`
- **AND** `n.txt` does not contain `x`

### Requirement: Redirection ends at the prompt
Before each prompt, the shell MUST close any redirected files, clear both redirect bits and the hold bit, and leave the four program file handles free. This MUST also happen after a program is stopped with Ctrl+C or an unknown opcode.

#### Scenario: Output returns to the screen
- **GIVEN** the operator entered `cat a > b`
- **WHEN** the next command is `cat a`
- **THEN** the bytes of `a` appear on the screen
