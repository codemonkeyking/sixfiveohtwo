## ADDED Requirements

### Requirement: rm removes files
`rm file...` MUST remove each named file. A missing name MUST print `rm: <file>: No such file or directory`, and a directory MUST print `rm: <file>: Is a directory` and stay. Either way `rm` MUST go on to the next name. `rm` with no name MUST print `rm: missing operand`.

#### Scenario: Remove a file
- **GIVEN** a root holding the file `a.txt`
- **WHEN** the operator enters `rm a.txt` and then `ls`
- **THEN** the listing does not show `a.txt`

#### Scenario: rm refuses a directory
- **GIVEN** a root holding the directory `bin`
- **WHEN** the operator enters `rm bin`
- **THEN** the shell prints `rm: bin: Is a directory`
- **AND** `bin` still exists

### Requirement: more pages text
`more file...` MUST print the files in order and, after every 23 rows of output, show `--More--` on the bottom row and wait for a key. Space MUST show the next 23 rows, Return the next row, and `q` MUST stop and return to the prompt. Other keys MUST be ignored. A line longer than 80 columns MUST count as the rows it fills.

#### Scenario: more stops after a screen
- **GIVEN** a file `long.txt` of 40 short lines
- **WHEN** the operator enters `more long.txt`
- **THEN** the screen shows lines 1 to 23 and `--More--`
- **AND** pressing Space shows lines 24 to 40 and the prompt

#### Scenario: q stops more
- **GIVEN** a file `long.txt` of 40 short lines
- **WHEN** the operator enters `more long.txt` and presses `q` at `--More--`
- **THEN** the next prompt appears and line 24 is not shown

### Requirement: more reads standard input and the keyboard
With no file, `more` MUST page its standard input. `more` MUST read its paging keys from the keyboard even when its input is redirected. When its output is redirected, `more` MUST copy the text without pausing. A missing file MUST print `more: <file>: No such file or directory` and continue with the next file.

#### Scenario: more pages redirected input
- **GIVEN** a file `long.txt` of 40 short lines
- **WHEN** the operator enters `more < long.txt`
- **THEN** the screen shows lines 1 to 23 and `--More--`

### Requirement: Any command redirects its input and output
For built-ins, `/bin` programs and paths, `> file` MUST create or truncate `file` and send the command's output there, and `< file` MUST take the command's key input from `file`. Each operator and its path MUST be separate words. The shell MUST remove both words before running the command, so a program's argument text does not contain them.

#### Scenario: ls into a file
- **GIVEN** a root holding only the directory `bin`
- **WHEN** the operator enters `ls > list.txt`
- **THEN** the host file `list.txt` holds `bin/` followed by LF
- **AND** the screen shows only the next prompt

#### Scenario: A program does not see the redirect words
- **GIVEN** `/bin/echo` prints its argument text
- **WHEN** the operator enters `echo hi > out.txt`
- **THEN** the host file `out.txt` holds `hi` followed by LF

### Requirement: A bad redirect stops the command
A redirect with no path MUST print `missing file after >` (or `<`). A second operator of the same kind MUST print `too many redirects`. An input file that cannot be read, or an output file that cannot be created, MUST print `<path>: <reason>`. In each case the command MUST NOT run.

#### Scenario: Missing input file
- **WHEN** the operator enters `cat < nope.txt`
- **THEN** the shell prints `nope.txt: No such file or directory`

#### Scenario: Missing path
- **WHEN** the operator enters `ls >`
- **THEN** the shell prints `missing file after >`

### Requirement: Commands can be piped
`a | b` MUST run `a` to completion with its output going to a temporary file, then run `b` with its input coming from that file. A line MAY hold several `|` words, and each stage MUST run in order. `|` MUST be its own word. Only the first stage MAY use `<` and only the last stage MAY use `>`. The temporary files MUST live outside the mounted root and MUST be removed before the next prompt, including after a stage is stopped.

#### Scenario: Pipe into more
- **GIVEN** a file `long.txt` of 40 short lines
- **WHEN** the operator enters `cat long.txt | more`
- **THEN** the screen shows lines 1 to 23 and `--More--`

#### Scenario: Three stages into a file
- **GIVEN** a file `a` holding `xyz`
- **WHEN** the operator enters `cat a | cat | cat > b`
- **THEN** the host file `b` holds `xyz`
- **AND** `ls` shows no temporary files

### Requirement: A bad pipeline stops the line
A `|` with no command on one side MUST print `missing command near |`. A `<` after the first stage, or a `>` before the last, MUST print `misplaced redirect`. In either case no stage MUST run. A stage that cannot start, or that is stopped, MUST print its error, and the later stages MUST NOT run.

#### Scenario: Empty stage
- **WHEN** the operator enters `ls |`
- **THEN** the shell prints `missing command near |`

#### Scenario: A stage that cannot start
- **WHEN** the operator enters `nope | more`
- **THEN** the shell prints `nope: command not found`
- **AND** `more` does not run

## MODIFIED Requirements

### Requirement: cat prints files
`cat file...` MUST print each file's bytes in order, LF as a new line. A missing file MUST print `cat: <file>: No such file or directory` and continue with the next file. With no file, `cat` MUST copy its standard input to its output: typed lines when input is the keyboard, until Ctrl+D on an empty line, or the input file's bytes until its end.

#### Scenario: cat two files
- **GIVEN** files `a` holding `1` and `b` holding `2`
- **WHEN** the operator enters `cat a b`
- **THEN** the shell prints `1` then `2`

#### Scenario: cat copies redirected input
- **GIVEN** a file `a` holding `xyz`
- **WHEN** the operator enters `cat < a > b`
- **THEN** the host file `b` holds `xyz`

### Requirement: cat redirects into a file
`cat > file` MUST create or truncate `file` and write each typed line, ending in LF, until the operator presses Ctrl+D on an empty line. Typed characters MUST still echo on the screen. `cat src... > file` MUST write the bytes of the sources into `file` instead of the screen. `>` MUST be its own word.

#### Scenario: Type a file
- **WHEN** the operator enters `cat > n.txt`, types `hello`, Return, and Ctrl+D
- **THEN** the host file `n.txt` holds `hello` followed by LF

#### Scenario: Copy a file
- **GIVEN** a file `a` holding `xyz`
- **WHEN** the operator enters `cat a > b`
- **THEN** the host file `b` holds `xyz`
