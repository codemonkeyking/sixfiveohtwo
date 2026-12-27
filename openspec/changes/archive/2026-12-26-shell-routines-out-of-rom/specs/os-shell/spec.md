# Spec Delta

## ADDED Requirements

### Requirement: The resident shell gives programs the text of an error
JSR `$BB0F` (`SHERRT`) with an error code in A MUST return the address of its NUL-terminated text in A (low) and X (high). An unknown code MUST give `I/O error`. The text MUST be in the part of the shell that stays while a program runs.

#### Scenario: A known code
- **GIVEN** a program that calls `$BB0F` with A = 2 and prints the string it returns
- **WHEN** the operator runs it from the shell
- **THEN** the screen shows `No such file or directory`

#### Scenario: An unknown code
- **GIVEN** the same program with A = 99
- **WHEN** the operator runs it from the shell
- **THEN** the screen shows `I/O error`

#### Scenario: A program that uses the C stack
- **GIVEN** the same program, which first overwrites `$C800`–`$CFFF`
- **WHEN** the operator runs it with A = 2
- **THEN** the screen shows `No such file or directory`

### Requirement: The resident shell prints names in columns for programs
JSR `$BB12` (`SHCOLS`) MUST print the names in slots 0 on of bank 1 in the columns that `ls` shows, with their number (1–255) in `$50` and the length of the longest (1–38) in `$51`. It MUST work while a program runs that has overwritten `$C800`–`$CFFF`.

#### Scenario: Three names from a program
- **GIVEN** a program that overwrites `$C800`–`$CFFF`, puts `a`, `b` and `c` in slots 0 to 2, and calls `$BB12` with `$50` = 3 and `$51` = 1
- **WHEN** the operator runs it from the shell
- **THEN** the screen shows the row `a  b  c`
