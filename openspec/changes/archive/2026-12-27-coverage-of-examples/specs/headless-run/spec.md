# Spec Delta

## ADDED Requirements

### Requirement: A run can tell which lines ran
With `-coverage file,file`, where the files are the `.asm` or, with `-root`, the `.c` sources of programs, `six` MUST print a table when the run ends. For each source file it MUST have how many of the lines with instructions ran in any of these programs, the numbers of those that never did, and those with a conditional branch that went only one way.

#### Scenario: One assembly file
- **WHEN** a program with a branch over two lines runs with `-coverage`
- **THEN** the table lists the two lines as never run, and the branch as going one way

#### Scenario: Segments
- **WHEN** a C program has functions in two segments, and calls one of them
- **THEN** only the lines of that one have run

### Requirement: Coverage is of the named programs and not of tests
In a `-root` session only runs of the programs named with `-coverage` MUST count. Files whose names end in `_test` and those of `lib/test` MUST be left out of the table.

#### Scenario: Two tests of one file
- **WHEN** one test calls a routine of `part.asm` and another test calls a second one
- **THEN** the lines of both routines have run, and the tests have no rows

### Requirement: Coverage refuses what it cannot follow
Two programs with the same name, `-profile` beside `-coverage`, and a source that cannot be read or built MUST be errors that name `-coverage`.

#### Scenario: The same name twice
- **WHEN** `-coverage a/p.asm,b/p.asm` is given
- **THEN** `six` exits with an error naming `p`
