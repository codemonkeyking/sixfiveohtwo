# serial-port Specification

## Purpose

A serial chip after the 6551 that programs poll, attached to TCP by an option of `six`, with a device file and a terminal program.

## Requirements

### Requirement: The serial chip is polled at $08F0
A store to `SERDATA` (`$08F0`) MUST send a byte, and a load MUST take the next received one, or `$00` when there is none. `SERSTAT` (`$08F1`) MUST read bit 3 as 1 while a byte is there, bit 4 as 1 while there is room to send, bit 5 as 1 while nobody is connected, and bit 6 as 1 while no line is attached. Loads of `SERSTAT` MUST NOT take a byte. The rest of the slot MUST read `$00`.

#### Scenario: No line
- **WHEN** a program loads `$08F1` in a run without `-serial`
- **THEN** it reads `$70`

#### Scenario: A byte comes in
- **GIVEN** the other side has sent `A`
- **WHEN** a program loads `$08F1`, `$08F0` and `$08F1`
- **THEN** it reads `$18`, `$41` and `$10`

### Requirement: -serial attaches the line to TCP
`six -serial host:port` MUST connect to that address before anything runs, and MUST fail with the reason when it cannot. `six -serial :port` MUST wait for callers on the loopback address of this computer only, one at a time, and MUST start at once. When the run ends, what was sent MUST still go out, for at most two seconds.

#### Scenario: Nobody answers
- **WHEN** `six -serial 127.0.0.1:1 file.asm` runs and nothing listens there
- **THEN** it ends with an error that starts with `-serial: ` and nothing ran

#### Scenario: A second caller
- **GIVEN** a caller on `six -serial :6551`
- **WHEN** it hangs up and another one calls
- **THEN** the machine talks to the second one

### Requirement: /dev/serial is a file and a redirect
Opened as a file, `/dev/serial` MUST pass bytes unchanged. A read MUST wait for a byte and then take those that are there, and MUST return 0 bytes when the other side has hung up. `< /dev/serial` and `> /dev/serial` MUST work for every command, with Return as LF on the line, as in files. Without a line, opening it MUST fail with `I/O error`. Ctrl+C MUST stop a program that waits on it.

#### Scenario: A listing over the line
- **WHEN** the operator enters `ls > /dev/serial`
- **THEN** the other side gets the listing, with LF after each row

#### Scenario: Input from the line
- **GIVEN** the other side sends `one`, LF, `two`, LF and hangs up
- **WHEN** the operator enters `grep t < /dev/serial`
- **THEN** the screen shows `two`

### Requirement: term talks over the line
`/bin/term` MUST show what comes in and send what is typed, Return as LF, until Ctrl+D is typed or the other side hangs up. With `-e` it MUST also show what is typed. Without a line it MUST say so and end with status 1.

#### Scenario: A short talk
- **GIVEN** a line on which the other side sends `hi` and LF
- **WHEN** the operator enters `term` and types `yo` and Return
- **THEN** the screen shows `hi`
- **AND** the other side gets `yo` and LF

### Requirement: The command and control registers only keep a value
`SERCMD` (`$08F2`) and `SERCTL` (`$08F3`) MUST read back what was stored and do nothing else, and a store to `SERSTAT` (`$08F1`) MUST clear both.

#### Scenario: Stored, read and cleared
- **GIVEN** a program has stored `$0B` at `$08F2` and `$1F` at `$08F3`, and read both back
- **WHEN** it stores any value at `$08F1`
- **THEN** `$08F2` and `$08F3` read `$00`
