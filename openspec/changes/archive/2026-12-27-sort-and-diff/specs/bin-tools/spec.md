# Spec Delta

## ADDED Requirements

### Requirement: sort puts lines in order
`sort [-nru] [file...]` MUST print the lines of all files, or of standard input, ordered by their bytes. `-n` MUST order by the whole number, of any length and with an optional minus, that a line starts with, and lines without one as 0. `-r` MUST turn the order, and `-u` MUST print only the first of lines that compare as the same. Lines that compare as the same MUST stay as they came. After an error nothing MUST be sorted, and the exit status MUST be 2.

#### Scenario: Numbers in a pipe
- **GIVEN** a file `n` with the lines `10 b`, `9 a` and `10 b`
- **WHEN** the operator enters `cat n | sort -nu`
- **THEN** `9 a` and `10 b` are printed

### Requirement: diff tells what changed
`diff old new` MUST print the changes that turn `old` into `new`, each with its line numbers and `a`, `c` or `d`, its old lines after `< ` and its new lines after `> `. With files that differ in few lines the changes MUST be the fewest possible. A last line without a new line at its end MUST differ from one with it and MUST be told. `-q` MUST print only that the files differ. The exit status MUST be 0 when they are the same, 1 when they differ and 2 after an error.

#### Scenario: A line changed
- **GIVEN** `old` with the lines `a b c` and `new` with the lines `a B c`
- **WHEN** the operator enters `diff old new`
- **THEN** `2c2`, `< b`, `---` and `> B` are printed

#### Scenario: Nothing changed
- **WHEN** the operator enters `diff old old && echo same`
- **THEN** `same` is printed
