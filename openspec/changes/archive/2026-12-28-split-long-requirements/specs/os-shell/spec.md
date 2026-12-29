# Spec Delta

## MODIFIED Requirements

### Requirement: A path runs that file
A command word that contains `/` MUST run the file at that path, resolved from the current directory, without searching `/bin`. A path ending in `.asm` MUST be assembled at its origin, with `.include` resolved from that file's directory. A path ending in `.c` MUST be compiled with the `six` target, with `#include "..."` resolved from that file's directory, and loaded as a binary. Any other path MUST load as a binary whose first two bytes are its load address.

#### Scenario: Run an assembly file by relative path
- **GIVEN** a root holding `games/hi.asm`, which prints `HI` with COUT and returns
- **WHEN** the operator enters `cd games` and then `./hi.asm`
- **THEN** the screen shows `HI`
- **AND** a new prompt `/games$ ` follows

#### Scenario: Run a binary by absolute path with arguments
- **GIVEN** a root holding `tools/echo`, a binary that prints its argument text
- **WHEN** the operator enters `/tools/echo one two`
- **THEN** the screen shows `one two`

#### Scenario: Run a C file by path
- **GIVEN** the root `examples/`
- **WHEN** the operator enters `./hello.c`
- **THEN** the screen shows `HELLO`
- **AND** a new prompt `/$ ` follows

### Requirement: The shell runs queued command lines
A program MUST be able to queue command lines (up to 16, 79 characters each) through a syscall. The syscall MUST fail with `EFBIG` and leave the queue unchanged when the queue is full or the line is too long. When the program returns, the shell MUST echo and run each queued line in order as if typed, with redirection and pipes. The shell MUST discard the rest of the queue after a line that ends with an error or a nonzero status, and MUST print a prompt after the last one.

#### Scenario: Two lines run
- **GIVEN** a program that queues `echo one` and `echo two`
- **WHEN** it returns
- **THEN** the screen shows both echoed lines and `one` and `two`

#### Scenario: A failure stops the queue
- **GIVEN** a queue of `nosuch` then `echo two`
- **WHEN** the shell runs it
- **THEN** it prints the `nosuch` error and does not run `echo two`

#### Scenario: The queue is full
- **GIVEN** 16 queued lines
- **WHEN** a program queues a 17th
- **THEN** the call returns `EFBIG` and the 16 lines run unchanged

#### Scenario: A long line is refused
- **WHEN** a program queues a line of 80 characters
- **THEN** the call returns `EFBIG` and nothing is queued

#### Scenario: A nonzero exit status drops the queue
- **GIVEN** a queue holding `echo two` and a program that exits with status 1
- **WHEN** the program returns
- **THEN** `echo two` does not run and the exit status byte reads 0 at the next prompt

## ADDED Requirements

### Requirement: A program run by path gets its arguments
A program that is run by its path MUST get its arguments as a `/bin` program does.

#### Scenario: Arguments of an assembly file
- **GIVEN** a root holding `args.asm`, which prints its argument text
- **WHEN** the operator enters `./args.asm one two`
- **THEN** the screen shows `one two`

### Requirement: The machine holds the queue of command lines
The queue of command lines MUST be held in the machine's own memory (an aux bank), not by the host.

#### Scenario: A queued line is in a bank
- **WHEN** a program queues `echo one`
- **THEN** an aux bank holds the text `echo one`
