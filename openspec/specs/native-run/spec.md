# native-run Specification

## Purpose

In native build mode the shell runs a `.asm` or `.c` program by building it with `cc` inside the machine, so no host assembler or compiler is needed.

## Requirements

### Requirement: run builds, then runs
`run path args` MUST queue the stages `cc -u -o <path without extension>.img <path>` would queue (it shares their code, because queued lines run in order and a `cc` line queued by `run` would run its stages after the image) and then `./<path without extension>.img args`. A failing `cc` MUST stop the queue before the program runs.

#### Scenario: Run a C program
- **GIVEN** `bin/hi.c` and the toolchain images
- **WHEN** the operator enters `run bin/hi.c`
- **THEN** the program runs and `bin/hi.img` exists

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

### Requirement: The mode is chosen by flag
`six -build host` MUST use the host assembler and compiler; `-build native` MUST use `run`. Without the flag, `-headless` MUST use host and an interactive `-root` MUST use native.

#### Scenario: Headless default
- **WHEN** `six -headless -root dir` runs a `.asm` program
- **THEN** the host assembler builds it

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

### Requirement: A fresh image runs directly
In native build mode a command that resolves to `name.asm` or `name.c` MUST run `name.img` beside it, as any image and without `run`, when that is an image that loads and is not older than the source and the files that it includes.

#### Scenario: A redirect after the first run
- **GIVEN** native mode, all the tools in `/bin`, and a program that was built by an earlier run
- **WHEN** the operator enters it with `> out.txt`
- **THEN** the host file `out.txt` holds its output, and no `run` line is shown

#### Scenario: An edited include
- **GIVEN** native mode and `bin/p.asm`, which is built and includes `letter.asm`
- **WHEN** `letter.asm` changes and the operator enters `p`
- **THEN** the program is built again and then runs

### Requirement: Native mode needs the tools
While `/bin/run`, `/bin/cc` and `/bin/asm` (and for C `/bin/cpp`, `/bin/mcc` and `/bin/mcg65`) are not images that fit in memory, plain or with segments, native mode MUST build as `-build host` does.

#### Scenario: Only an assembler
- **GIVEN** native mode and a root without `/bin/run`
- **WHEN** the operator enters `hello` for `bin/hello.asm`
- **THEN** the host assembles it and it runs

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

### Requirement: What follows a command waits for its build
When a command of a queued line has to be built, the rest of that line and the lines behind it in the queue MUST wait until the command has run. A build that fails MUST count as a command that fails, so that `;` and `||` go on. When more than 13 lines wait, the shell MUST print `too many commands` and not build.

#### Scenario: A list in the queue
- **GIVEN** native mode, `a.c`, which is not built, and a program that queues `./a.c ; echo b` and `echo c`
- **WHEN** the operator runs that program
- **THEN** `a.c` is built and runs, and after it `b` and `c` are printed

#### Scenario: A build that fails
- **GIVEN** native mode, `bad.asm`, which has an error, and a program that queues `./bad.asm || echo b`
- **WHEN** the operator runs that program
- **THEN** `b` is printed

### Requirement: A build does not change the status
A command that has to be built MUST see the `$?` that it would see if it was built already.

#### Scenario: The status of the command before
- **GIVEN** native mode, `/bin/echo.asm`, which is not built, and a command that ended with status 3
- **WHEN** the operator enters `echo $?`
- **THEN** `echo` is built, and `3` is printed
