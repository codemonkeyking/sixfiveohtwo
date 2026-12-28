# Spec Delta

## ADDED Requirements

### Requirement: cc shows how far a build is
Each stage that `cc` or `run` starts MUST show its place among those that run, its name and that of the source, a dot for every so many lines that it reads, and at the end the lines read or the bytes of the program. This MUST go to the screen and not into a file. An error or warning MUST start on a line of its own. With `cc -q` only errors and warnings MUST be shown.

#### Scenario: A C program
- **WHEN** the operator enters `cc -o hi src/hi.c`
- **THEN** `1/3 cpp hi.c 2 lines`, `2/3 mcc hi.c` and `3/3 asm hi.c` appear, each on its line

#### Scenario: A mistake
- **WHEN** `mcc` finds an error in `bad.c`
- **THEN** the line after `2/3 mcc bad.c` is the error

#### Scenario: Quiet
- **WHEN** the operator enters `cc -q -o hi src/hi.c`
- **THEN** the next line is the prompt
