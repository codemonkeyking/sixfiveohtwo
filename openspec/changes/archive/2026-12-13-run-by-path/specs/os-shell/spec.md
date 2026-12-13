## ADDED Requirements

### Requirement: A path runs that file
A command word that contains `/` MUST run the file at that path, resolved from the current directory, without searching `/bin`. A path ending in `.asm` MUST be assembled at its origin, with `.include` resolved from that file's directory. Any other path MUST load as a binary whose first two bytes are its load address. The program MUST get its arguments as a `/bin` program does.

#### Scenario: Run an assembly file by relative path
- **GIVEN** a root holding `games/hi.asm`, which prints `HI` with COUT and returns
- **WHEN** the operator enters `cd games` and then `./hi.asm`
- **THEN** the screen shows `HI`
- **AND** a new prompt `/games$ ` follows

#### Scenario: Run a binary by absolute path with arguments
- **GIVEN** a root holding `tools/echo`, a binary that prints its argument text
- **WHEN** the operator enters `/tools/echo one two`
- **THEN** the screen shows `one two`

### Requirement: A program can draw frames with BRK
While a `/bin` or path program runs, each BRK MUST show the page, latch a pending key in `KEYLAT`, and continue after the BRK, as under the monitor's `RUN`. A key the program leaves latched MUST be cleared before the next prompt.

#### Scenario: life runs until a key
- **GIVEN** the root `examples/`
- **WHEN** the operator enters `./life.asm`
- **THEN** generations draw and no prompt appears
- **WHEN** the operator presses a key
- **THEN** the shell prompt `/$ ` returns

### Requirement: A stopped program returns to the shell
Ctrl+C during a program MUST stop it and print `<name>: interrupted`. A program that reaches an unknown opcode MUST stop and print `<name>: stopped at $<pc> (unknown)`. Either way the shell MUST prompt again and the session MUST stay open.

#### Scenario: Ctrl+C stops a framed program
- **GIVEN** `bin/frames.asm`, which BRKs once per frame until a key is latched
- **WHEN** the operator enters `frames` and presses Ctrl+C
- **THEN** the shell prints `frames: interrupted` and prompts again

#### Scenario: An unknown opcode stops a program
- **GIVEN** `bin/crash`, a binary at `$A000` holding `EA 02`
- **WHEN** the operator enters `crash`
- **THEN** the shell prints `crash: stopped at $A001 (unknown)` and prompts again

### Requirement: A path that cannot run is reported
A missing path MUST print `<path>: No such file or directory`, and a directory MUST print `<path>: Is a directory`. A program at a path that would write `$D000`–`$FFFF` MUST be refused with memory unchanged. A bare word without `/` MUST still look only in `/bin`.

#### Scenario: A missing path is not looked up in /bin
- **GIVEN** a root holding `bin/hi.asm` and no file `x/hi`
- **WHEN** the operator enters `x/hi`
- **THEN** the shell prints `x/hi: No such file or directory`

#### Scenario: A directory path is refused
- **WHEN** the operator enters `./bin`
- **THEN** the shell prints `./bin: Is a directory`

#### Scenario: A path aimed at ROM is refused
- **GIVEN** a root holding `bad.asm` with `* = $F000`
- **WHEN** the operator enters `./bad.asm`
- **THEN** the shell prints `./bad.asm: writes firmware at $F000`

#### Scenario: A bare name still means /bin
- **GIVEN** a root holding `hi.asm` and no `bin/hi` or `bin/hi.asm`
- **WHEN** the operator enters `hi.asm`
- **THEN** the shell prints `hi.asm: command not found`

### Requirement: mon loads a file first
`mon path` MUST load the file at `path`, resolved from the current directory, before entering the monitor: a `.asm` file assembled at its origin, any other file as a binary whose first two bytes are its load address. It MUST print the load address as `$XXXX` and MUST NOT run the program. A file that cannot load MUST print `mon: <path>: <reason>` and stay at the shell.

#### Scenario: Load a program into the monitor
- **GIVEN** `hi.asm` in the current directory with `* = $A100`
- **WHEN** the operator enters `mon hi.asm`
- **THEN** the screen shows `$A100` and the monitor prompt `* `
- **AND** `A100.A101` holds the assembled bytes

#### Scenario: A file that cannot load stays in the shell
- **WHEN** the operator enters `mon nope.asm`
- **THEN** the shell prints `mon: nope.asm: No such file or directory` and prompts again

## MODIFIED Requirements

### Requirement: mon enters the monitor
`mon` MUST enter the hex monitor with the shell's state left in memory. The monitor's `X` or `Q` MUST return to the shell prompt while a root is mounted, and the shell's `exit` MUST end the session.

#### Scenario: Monitor from the shell
- **WHEN** the operator enters `mon`
- **THEN** the monitor prompt `* ` appears

#### Scenario: Leaving the monitor returns to the shell
- **GIVEN** the operator entered `mon`
- **WHEN** the operator enters `X`
- **THEN** the shell prompt `/$ ` appears and the session stays open
