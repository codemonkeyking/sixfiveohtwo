# Spec Delta

## MODIFIED Requirements

### Requirement: A run can be profiled
With `-profile file`, where the file is the `.asm` or, with `-root`, the `.c` source of the program, `six` MUST print a table when the run ends: for each routine that ran its own cycles and their share, the cycles including what it called, and the number of calls, with the most cycles first, and the total. A source that cannot be read or built MUST be an error naming `-profile`.

#### Scenario: A file run
- **WHEN** a routine of 57 cycles is called three times
- **THEN** its row has 171 cycles and 3 calls

#### Scenario: A C program in the shell
- **WHEN** `six -headless -root dir -profile dir/p.c` reads `./p.c`
- **THEN** the table names the functions of `p.c`

#### Scenario: No root
- **WHEN** a `.c` file is given without `-root`
- **THEN** `six` exits with an error naming `-profile`

## ADDED Requirements

### Requirement: A profile counts recursive calls once
In the table of `-profile`, recursive calls MUST NOT be counted twice.

#### Scenario: A routine that calls itself
- **WHEN** a routine calls itself three times and returns
- **THEN** its cycles including what it called are no more than the total

### Requirement: A profile of a session counts one program
In a `-root` session with `-profile`, only runs of the program with that name MUST count.

#### Scenario: Another program runs too
- **GIVEN** a session with `-profile dir/p.c`
- **WHEN** it runs `./q.c` and then `./p.c`
- **THEN** no routine of `q.c` is in the table

### Requirement: A profile shows the ROM apart
In the table of `-profile`, code of the ROM MUST have a row of its own.

#### Scenario: A program that prints
- **WHEN** a profiled program calls COUT
- **THEN** the cycles spent in the ROM are in the row of the ROM
