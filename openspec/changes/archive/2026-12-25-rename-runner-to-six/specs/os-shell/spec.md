# Spec Delta

## MODIFIED Requirements

### Requirement: The shell prompts with the current directory
The shell MUST print the absolute current directory followed by `$ ` and read one line with the cursor. Words MUST be separated by spaces. An empty line MUST print a new prompt. The prompt MUST start on a new row.

#### Scenario: Prompt at the root
- **WHEN** `six -root dir` boots
- **THEN** the screen shows the prompt `/$ `

#### Scenario: Prompt after cd
- **GIVEN** a mounted root holding the directory `bin`
- **WHEN** the operator enters `cd bin`
- **THEN** the next prompt is `/bin$ `

### Requirement: Other commands load from /bin
A command that is not built in MUST run `/bin/<name>` when that file exists, otherwise `/bin/<name>.asm`, and otherwise `/bin/<name>.c`. A binary's first two bytes MUST be its little-endian load address and the rest MUST load there. A `.asm` program MUST be assembled at its origin, as `RUN` does. A `.c` program MUST be compiled with the `six` target and loaded as a binary. A missing command MUST print `<name>: command not found`.

#### Scenario: Run an assembly program from /bin
- **GIVEN** a root holding `bin/hello.asm` that prints `HELLO` with COUT and returns
- **WHEN** the operator enters `hello`
- **THEN** the screen shows `HELLO`
- **AND** a new prompt follows

#### Scenario: A binary in /bin takes precedence
- **GIVEN** a root holding both `bin/hi` (a binary loading at `$A000`) and `bin/hi.asm`
- **WHEN** the operator enters `hi`
- **THEN** the binary runs

#### Scenario: Assembly takes precedence over C
- **GIVEN** a root holding both `bin/hi.asm` and `bin/hi.c`
- **WHEN** the operator enters `hi`
- **THEN** the assembly program runs

#### Scenario: Run a C program from /bin
- **GIVEN** a root holding only `bin/cecho.c`
- **WHEN** the operator enters `cecho one`
- **THEN** the C program runs and the screen shows its output

#### Scenario: Unknown command
- **WHEN** the operator enters `frob`
- **THEN** the shell prints `frob: command not found`

#### Scenario: Arguments reach the program
- **GIVEN** a root holding `bin/echo.asm`, which prints its argument text
- **WHEN** the operator enters `echo one two`
- **THEN** the screen shows `one two`

### Requirement: A path runs that file
A command word that contains `/` MUST run the file at that path, resolved from the current directory, without searching `/bin`. A path ending in `.asm` MUST be assembled at its origin, with `.include` resolved from that file's directory. A path ending in `.c` MUST be compiled with the `six` target, with `#include "..."` resolved from that file's directory, and loaded as a binary. Any other path MUST load as a binary whose first two bytes are its load address. The program MUST get its arguments as a `/bin` program does.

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

### Requirement: The machine boots the shell from /bin/sh
Booting with a mounted root MUST load `/bin/sh` (an image, else `/bin/sh.asm`) to `$BB00`–`$C7FF` and jump to it, and the prompt MUST appear as before. The shell MUST stay resident while programs run, and a program MUST return to it with RTS. `SHELL` `$D91E`, `SHABORT` `$D921` and `SHWARM` `$D924` MUST keep their addresses and reach the shell's entries.

#### Scenario: Boot loads the shell
- **GIVEN** a root holding `bin/sh.asm`
- **WHEN** `six -root dir` boots
- **THEN** the screen shows the prompt `/$ `
- **AND** `$BB00` holds a `JMP`
