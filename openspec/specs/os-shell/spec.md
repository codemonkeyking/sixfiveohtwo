# os-shell Specification

## Purpose

A small Linux-style shell in ROM: a prompt with the current directory, `cd`, `mkdir`, `ls`, and `cat` built in, output redirection for `cat`, and every other command loaded from `/bin`.

## Requirements

### Requirement: The shell prompts with the current directory
The shell MUST print the absolute current directory followed by `$ ` and read one line with the cursor. Words MUST be separated by spaces. An empty line MUST print a new prompt. The prompt MUST start on a new row.

#### Scenario: Prompt at the root
- **WHEN** `go65 -root dir` boots
- **THEN** the screen shows the prompt `/$ `

#### Scenario: Prompt after cd
- **GIVEN** a mounted root holding the directory `bin`
- **WHEN** the operator enters `cd bin`
- **THEN** the next prompt is `/bin$ `

### Requirement: cd changes the current directory
`cd dir` MUST change to `dir`. `cd` with no argument MUST change to `/`. A missing target or a file MUST print `cd: <dir>: No such file or directory` or `cd: <dir>: Not a directory` and leave the directory unchanged.

#### Scenario: cd to a missing directory
- **WHEN** the operator enters `cd nope`
- **THEN** the shell prints `cd: nope: No such file or directory`
- **AND** the prompt is unchanged

### Requirement: mkdir creates a directory
`mkdir dir` MUST create one directory. An existing name MUST print `mkdir: <dir>: File exists`, and a missing parent MUST print `mkdir: <dir>: No such file or directory`.

#### Scenario: mkdir then ls
- **WHEN** the operator enters `mkdir src` and then `ls`
- **THEN** the listing shows `src/`

### Requirement: ls lists a directory
`ls [dir]` MUST print the entries of `dir`, or of the current directory, one per line in name order, with `/` after directory names. `ls -l` MUST print `d` or `-`, the size right-aligned in eight columns (`-` for directories), and the name. `ls` of a file MUST print that file's name.

#### Scenario: Long listing
- **GIVEN** a root holding the directory `bin` and the 5-byte file `a.txt`
- **WHEN** the operator enters `ls -l`
- **THEN** the shell prints `-        5 a.txt` and `d        - bin/`

### Requirement: cat prints files
`cat file...` MUST print each file's bytes in order, LF as a new line. A missing file MUST print `cat: <file>: No such file or directory` and continue with the next file.

#### Scenario: cat two files
- **GIVEN** files `a` holding `1` and `b` holding `2`
- **WHEN** the operator enters `cat a b`
- **THEN** the shell prints `1` then `2`

### Requirement: cat redirects into a file
`cat > file` MUST create or truncate `file` and write each typed line, ending in LF, until the operator presses Ctrl+D on an empty line. `cat src... > file` MUST write the bytes of the sources into `file` instead of the screen. `>` MUST be its own word.

#### Scenario: Type a file
- **WHEN** the operator enters `cat > n.txt`, types `hello`, Return, and Ctrl+D
- **THEN** the host file `n.txt` holds `hello` followed by LF

#### Scenario: Copy a file
- **GIVEN** a file `a` holding `xyz`
- **WHEN** the operator enters `cat a > b`
- **THEN** the host file `b` holds `xyz`

### Requirement: Other commands load from /bin
A command that is not built in MUST run `/bin/<name>` when that file exists, and otherwise `/bin/<name>.asm`. A binary's first two bytes MUST be its little-endian load address and the rest MUST load there. A `.asm` program MUST be assembled at its origin, as `RUN` does. A missing command MUST print `<name>: command not found`.

#### Scenario: Run an assembly program from /bin
- **GIVEN** a root holding `bin/hello.asm` that prints `HELLO` with COUT and returns
- **WHEN** the operator enters `hello`
- **THEN** the screen shows `HELLO`
- **AND** a new prompt follows

#### Scenario: A binary in /bin takes precedence
- **GIVEN** a root holding both `bin/hi` (a binary loading at `$A000`) and `bin/hi.asm`
- **WHEN** the operator enters `hi`
- **THEN** the binary runs

#### Scenario: Unknown command
- **WHEN** the operator enters `frob`
- **THEN** the shell prints `frob: command not found`

#### Scenario: Arguments reach the program
- **GIVEN** a root holding `bin/echo.asm`, which prints its argument text
- **WHEN** the operator enters `echo one two`
- **THEN** the screen shows `one two`

### Requirement: The shell calls a /bin program and waits for it
The shell MUST JSR the program's load address with a zero-page pointer to the argument text (the rest of the line after the command word), and MUST print a new prompt when the program returns with RTS. A program that would write `$D000`–`$FFFF` MUST NOT load, and the shell MUST print the loader's error.

#### Scenario: A program aimed at ROM does not load
- **GIVEN** a root holding `bin/bad.asm` with origin `$F000`
- **WHEN** the operator enters `bad`
- **THEN** the shell prints `bad: writes firmware at $F000`

### Requirement: A program can take the terminal full screen
The OS MUST offer a `screen` syscall. With A nonzero, a terminal session MUST read keys one at a time without waiting for Return and MUST repaint the 80×24 text page after each key. With A zero, it MUST restore line input. In the text window, the call MUST change nothing. The shell MUST restore line input when a program returns.

#### Scenario: A single key reaches vi
- **GIVEN** `vi t.asm` is open on a terminal
- **WHEN** the operator presses `j` without Return
- **THEN** the cursor moves down and the terminal shows the repainted page

#### Scenario: Line mode after quit
- **WHEN** the operator quits `vi` with `:q`
- **THEN** the next shell command is read as a full line ending in Return

### Requirement: mon enters the monitor
`mon` MUST enter the hex monitor with the shell's state left in memory.

#### Scenario: Monitor from the shell
- **WHEN** the operator enters `mon`
- **THEN** the monitor prompt `* ` appears
