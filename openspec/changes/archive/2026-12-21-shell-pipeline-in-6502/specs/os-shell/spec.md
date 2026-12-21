## ADDED Requirements

### Requirement: The shell parses pipelines and redirects in 6502 code
The shell MUST split a typed line at `|` words and take `<` and `>` with their paths in 6502 code, without asking the host to parse the line. A line with no operator MUST run exactly as before. The host MUST be asked only to open and close each stage's redirected or piped streams. The stage list MUST live where a program loaded by an earlier stage cannot overwrite it. Every error message of the existing redirect and pipe requirements MUST be unchanged.

#### Scenario: A three-stage pipeline still runs
- **GIVEN** a file `a` holding `xyz`
- **WHEN** the operator enters `cat a | cat | cat > b`
- **THEN** the host file `b` holds `xyz`

#### Scenario: A program cannot break the stage list
- **GIVEN** a first-stage program that writes over `$0200`–`$09FF` and main RAM from `$0800`
- **WHEN** the operator enters `thrash | more`
- **THEN** `more` still runs as the second stage

#### Scenario: Bad lines print the same messages
- **WHEN** the operator enters `ls |`, `ls >`, `ls > a > b`, or `ls | cat < a`
- **THEN** the shell prints `missing command near |`, `missing file after >`, `too many redirects`, and `misplaced redirect`, and runs nothing
