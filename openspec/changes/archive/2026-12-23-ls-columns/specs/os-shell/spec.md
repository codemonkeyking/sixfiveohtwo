# Spec Delta

## MODIFIED Requirements

### Requirement: ls lists a directory
`ls [dir]` MUST print the entries of `dir`, or of the current directory, in name order, with `/` after directory names. It MUST print one per line when its output goes to a file or a pipe. `ls -l` MUST always print one per line: `d` or `-`, the size right-aligned in eight columns (`-` for directories), and the name. `ls` of a file MUST print that file's name.

#### Scenario: Long listing
- **GIVEN** a root holding the directory `bin` and the 5-byte file `a.txt`
- **WHEN** the operator enters `ls -l`
- **THEN** the shell prints `-        5 a.txt` and `d        - bin/`

#### Scenario: Redirected listing
- **GIVEN** a root holding the files `a` and `b` and the directory `bin`
- **WHEN** the operator enters `ls > list.txt`
- **THEN** the host file `list.txt` holds `a`, `b`, `bin/` and `list.txt`, each followed by LF

#### Scenario: Piped listing
- **GIVEN** a root holding the files `a` and `b` and the directory `bin`
- **WHEN** the operator enters `ls | cat`
- **THEN** the shell prints `a`, `b` and `bin/` on a line each

## ADDED Requirements

### Requirement: ls prints columns on the screen
On the screen, `ls` of a directory MUST print the names in equal columns, each as wide as the longest name (with its `/`) plus two spaces. It MUST use as many columns as fit in 79 characters, not counting the two spaces after the last one, and the fewest rows that hold all names in that many columns. Names MUST run in order down each column, then on to the next. A row MUST NOT end in spaces or be followed by a blank row. An empty directory MUST print nothing.

#### Scenario: A few names share a row
- **GIVEN** a root holding the file `a.txt` and the directories `bin` and `src`
- **WHEN** the operator enters `ls`
- **THEN** the shell prints the single line `a.txt  bin/   src/`

#### Scenario: Names run down the columns
- **GIVEN** a directory `d` holding 30 files `file01` to `file30`
- **WHEN** the operator enters `ls d`
- **THEN** the shell prints three rows of ten names
- **AND** the first row starts `file01  file04  file07` and the last ends `file30`

#### Scenario: Two widest columns
- **GIVEN** a directory `d` holding two files with names of 38 characters
- **WHEN** the operator enters `ls d`
- **THEN** both names are on one row, and the prompt is on the next row

### Requirement: ls falls back to one name per line
On the screen, `ls` of a directory that has a name longer than 38 characters (with its `/`), or more than 255 entries, MUST print every entry in name order, one per line.

#### Scenario: A long name
- **GIVEN** a directory `d` holding the file `a` and a file whose name has 39 characters
- **WHEN** the operator enters `ls d`
- **THEN** the shell prints each name once, on a line of its own

#### Scenario: A large directory
- **GIVEN** a directory `d` holding 256 files
- **WHEN** the operator enters `ls d`
- **THEN** the shell prints all 256 names once, in name order, on a line each
