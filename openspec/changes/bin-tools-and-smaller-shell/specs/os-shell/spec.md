# Spec Delta

## ADDED Requirements

### Requirement: File commands are programs of /bin
`ls`, `cat`, `more`, `rm`, `mv`, `mkdir` and `clear` MUST be programs of `/bin`, found as any other command is. Only `cd`, `exit`, `mon` and `sh` MUST be built in.

#### Scenario: A root without them
- **GIVEN** a root that holds only `bin/sh.asm`
- **WHEN** the operator enters `ls`
- **THEN** the screen shows `ls: command not found`

#### Scenario: Replace a command
- **GIVEN** a root whose `bin/ls.asm` prints `MINE`
- **WHEN** the operator enters `ls`
- **THEN** the screen shows `MINE`

#### Scenario: Completion finds them once
- **GIVEN** the programs of `examples/bin`
- **WHEN** the operator types `mk`, Tab
- **THEN** the line is `mkdir `

### Requirement: A failed file command stops queued lines
A file command that reports an error MUST end with a nonzero exit status.

#### Scenario: rm of a missing file
- **GIVEN** a queue of `rm nope` then `echo two`
- **WHEN** the shell runs it
- **THEN** it prints `rm: nope: No such file or directory` and does not run `echo two`

### Requirement: more goes on to the next file
`more` with several files MUST go on to the next one after the last row of each, and count the rows across them.

#### Scenario: Two files
- **GIVEN** `a` of 20 short lines and `b` of 20 short lines
- **WHEN** the operator enters `more a b`
- **THEN** the screen shows the lines of `a`, lines 1 to 3 of `b` and `--More--`
