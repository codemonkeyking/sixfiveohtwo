# Spec Delta

## ADDED Requirements

### Requirement: A run can be profiled
With `-profile file`, where the file is the `.asm` or, with `-root`, the `.c` source of the program, `six` MUST print a table when the run ends: for each routine that ran its own cycles and their share, the cycles including what it called, and the number of calls, with the most cycles first, and the total. Recursive calls MUST NOT be counted twice. In a `-root` session only runs of the program with that name MUST count. Code of the ROM MUST have a row of its own. A source that cannot be read or built MUST be an error naming `-profile`.

#### Scenario: A file run
- **WHEN** a routine of 57 cycles is called three times
- **THEN** its row has 171 cycles and 3 calls

#### Scenario: A C program in the shell
- **WHEN** `six -headless -root dir -profile dir/p.c` reads `./p.c`
- **THEN** the table names the functions of `p.c`

#### Scenario: No root
- **WHEN** a `.c` file is given without `-root`
- **THEN** `six` exits with an error naming `-profile`

### Requirement: Screenshots at ticks
With `-screenshot file.png -ticks n,m`, `six` MUST also write `file-n.png` and `file-m.png` with the screen at the first stop at or after `n` and `m` times 17,050 cycles of the run. A number below 1, or `-ticks` without `-screenshot`, MUST be an error, and so MUST a run that ends before the last tick.

#### Scenario: Two ticks
- **WHEN** a program that changes the screen each tick runs with `-ticks 3,12`
- **THEN** the two pictures differ

#### Scenario: A short run
- **WHEN** the run ends before tick 500
- **THEN** the error names tick 500
