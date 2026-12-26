# Spec Delta

## ADDED Requirements

### Requirement: The host assembles the commands of the shell
In native mode the host MUST assemble `ls`, `cat`, `more`, `rm`, `mv`, `mkdir`, `clear`, `cp`, `head`, `wc` and `grep` when `/bin` has only their `.asm` source, so that they run at once and keep their pipes and redirects.

#### Scenario: A pipeline in native mode
- **GIVEN** native mode with all the tools in `/bin`, and a file `notes.txt`
- **WHEN** the operator enters `ls | grep notes`
- **THEN** the screen shows `notes.txt`, and no `run` line is shown

#### Scenario: A redirect in native mode
- **GIVEN** native mode with all the tools in `/bin`, and a file `a` that holds `xyz`
- **WHEN** the operator enters `cat a > b`
- **THEN** the host file `b` holds `xyz`

## MODIFIED Requirements

### Requirement: Native mode runs sources through run
In native build mode, a command that resolves to a `.asm` or `.c` file MUST run through `run` with the command's arguments instead of the host assembler or compiler, except `/bin/splash.asm` and the commands of the shell, which the host MUST assemble as it does `/bin/sh.asm`. A resolved binary MUST load as before and take precedence over a source. A miss MUST report `command not found` as before.

#### Scenario: Run an assembly program in native mode
- **GIVEN** native mode and a root holding `bin/hello.asm` and the `asm` image
- **WHEN** the operator enters `hello`
- **THEN** the output is the same as in host mode

#### Scenario: Arguments reach the program
- **GIVEN** native mode and `bin/echo.asm`
- **WHEN** the operator enters `echo one two`
- **THEN** the screen shows `one two`

#### Scenario: The startup screen
- **GIVEN** native mode with all the tools in `/bin`
- **WHEN** the operator enters `splash`
- **THEN** it runs at once, and no `run` line is shown
