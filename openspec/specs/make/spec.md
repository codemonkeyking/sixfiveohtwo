# make Specification

## Purpose

`make` rebuilds only the files whose prerequisites changed, by queueing the commands that bring each stale target up to date.

## Requirements

### Requirement: Rules read from a Makefile
`make` MUST read `Makefile` in the current directory, or the file named by `-f`, as lines of `target: prerequisites` followed by tab-indented command lines. Blank lines and `#` comments MUST be ignored. A line that fits no rule MUST stop `make` with `file:line: message`. `make` with no target MUST build the first rule's target.

#### Scenario: Default target
- **GIVEN** a Makefile whose first rule is `hello.asm: hello.i`
- **WHEN** the operator enters `make`
- **THEN** `make` considers `hello.asm`

### Requirement: Only stale targets run
A target MUST be stale when it does not exist or any prerequisite is newer. `make` MUST bring prerequisites up to date first, and MUST queue a stale rule's commands in order. A prerequisite with no rule and no file MUST stop `make` with `No rule to make target 'name'`.

#### Scenario: Nothing changed
- **GIVEN** `hello.asm` newer than `hello.i`, and `hello.i` newer than `hello.c`
- **WHEN** the operator enters `make`
- **THEN** the shell prints `make: 'hello.asm' is up to date.` and runs no command

#### Scenario: Source edited
- **GIVEN** the same files, then `hello.c` is written
- **WHEN** the operator enters `make`
- **THEN** the shell echoes and runs `cpp hello.c > hello.i` and then `mcc hello.i`

### Requirement: Pattern rules
A rule `%.i: %.c` MUST apply to any target ending `.i` whose `.c` file exists. In commands, `$@` MUST be the target and `$<` the first prerequisite.

#### Scenario: Pattern
- **GIVEN** `%.i: %.c` with command `cpp $< > $@`
- **WHEN** `make hello.i` queues it
- **THEN** the queued line is `cpp hello.c > hello.i`
