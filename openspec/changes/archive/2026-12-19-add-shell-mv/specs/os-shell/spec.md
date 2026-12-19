## ADDED Requirements

### Requirement: mv moves a file or directory
`mv src dst` MUST rename `src` to `dst`, or move it into `dst` when `dst` is a directory. On failure `mv` MUST print `mv: <src>: <message>` and leave both paths unchanged. `mv` with fewer than two names MUST print `mv: missing operand`. `mv` with more than two names MUST print `mv: too many operands` and move nothing.

#### Scenario: Rename a file
- **GIVEN** a root holding the file `a.txt`
- **WHEN** the operator enters `mv a.txt b.txt` and then `ls`
- **THEN** the listing shows `b.txt` and does not show `a.txt`

#### Scenario: Move a file into a directory
- **GIVEN** a root holding the file `a.txt` and the directory `docs`
- **WHEN** the operator enters `mv a.txt docs` and then `ls docs`
- **THEN** the listing shows `a.txt`

#### Scenario: mv reports a missing file
- **WHEN** the operator enters `mv nope b.txt`
- **THEN** the shell prints `mv: nope: No such file or directory`

#### Scenario: mv needs two names
- **WHEN** the operator enters `mv a.txt`
- **THEN** the shell prints `mv: missing operand`
