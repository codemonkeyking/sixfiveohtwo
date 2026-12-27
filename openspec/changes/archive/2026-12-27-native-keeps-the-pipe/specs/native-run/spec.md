# Spec Delta

## ADDED Requirements

### Requirement: The command runs again after the build
When a command has to be built in native mode, the shell MUST build it and then run the command as it was typed, with its arguments, pipe, redirects, variables and wildcards. Commands before it in the pipe run again. After eight builds without a prompt between them the shell MUST stop with `cannot build`.

#### Scenario: A redirect on the first run
- **GIVEN** native mode and `hi.c`, which is not built
- **WHEN** the operator enters `./hi.c three >> log`
- **THEN** its output is at the end of `log` and not on the screen

#### Scenario: Behind a pipe
- **GIVEN** native mode and `up.c`, which is not built
- **WHEN** the operator enters `cat notes.txt | ./up.c > out`
- **THEN** `out` has what `up` made of `notes.txt`

#### Scenario: A source from the future
- **GIVEN** a source whose time is an hour ahead
- **WHEN** the operator runs it
- **THEN** the shell prints `cannot build` and shows its prompt

## MODIFIED Requirements

### Requirement: Native mode runs sources through run
In native build mode, a command that resolves to a `.asm` or `.c` file MUST be built through `run` instead of the host assembler or compiler, unless its image is as new as the source, except `/bin/splash.asm` and the commands of the shell, which the host MUST assemble as it does `/bin/sh.asm`. A resolved binary MUST load as before and take precedence over a source. A miss MUST report `command not found` as before.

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
