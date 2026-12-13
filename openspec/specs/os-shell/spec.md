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
`mon` MUST enter the hex monitor with the shell's state left in memory. The monitor's `X` or `Q` MUST return to the shell prompt while a root is mounted, and the shell's `exit` MUST end the session.

#### Scenario: Monitor from the shell
- **WHEN** the operator enters `mon`
- **THEN** the monitor prompt `* ` appears

#### Scenario: Leaving the monitor returns to the shell
- **GIVEN** the operator entered `mon`
- **WHEN** the operator enters `X`
- **THEN** the shell prompt `/$ ` appears and the session stays open

### Requirement: A path runs that file
A command word that contains `/` MUST run the file at that path, resolved from the current directory, without searching `/bin`. A path ending in `.asm` MUST be assembled at its origin, with `.include` resolved from that file's directory. Any other path MUST load as a binary whose first two bytes are its load address. The program MUST get its arguments as a `/bin` program does.

#### Scenario: Run an assembly file by relative path
- **GIVEN** a root holding `games/hi.asm`, which prints `HI` with COUT and returns
- **WHEN** the operator enters `cd games` and then `./hi.asm`
- **THEN** the screen shows `HI`
- **AND** a new prompt `/games$ ` follows

#### Scenario: Run a binary by absolute path with arguments
- **GIVEN** a root holding `tools/echo`, a binary that prints its argument text
- **WHEN** the operator enters `/tools/echo one two`
- **THEN** the screen shows `one two`

### Requirement: A program can draw frames with BRK
While a `/bin` or path program runs, each BRK MUST show the page, latch a pending key in `KEYLAT`, and continue after the BRK, as under the monitor's `RUN`. A key the program leaves latched MUST be cleared before the next prompt.

#### Scenario: life runs until a key
- **GIVEN** the root `examples/`
- **WHEN** the operator enters `./life.asm`
- **THEN** generations draw and no prompt appears
- **WHEN** the operator presses a key
- **THEN** the shell prompt `/$ ` returns

### Requirement: A stopped program returns to the shell
Ctrl+C during a program MUST stop it and print `<name>: interrupted`. A program that reaches an unknown opcode MUST stop and print `<name>: stopped at $<pc> (unknown)`. Either way the shell MUST prompt again and the session MUST stay open.

#### Scenario: Ctrl+C stops a framed program
- **GIVEN** `bin/frames.asm`, which BRKs once per frame until a key is latched
- **WHEN** the operator enters `frames` and presses Ctrl+C
- **THEN** the shell prints `frames: interrupted` and prompts again

#### Scenario: An unknown opcode stops a program
- **GIVEN** `bin/crash`, a binary at `$A000` holding `EA 02`
- **WHEN** the operator enters `crash`
- **THEN** the shell prints `crash: stopped at $A001 (unknown)` and prompts again

### Requirement: A path that cannot run is reported
A missing path MUST print `<path>: No such file or directory`, and a directory MUST print `<path>: Is a directory`. A program at a path that would write `$D000`–`$FFFF` MUST be refused with memory unchanged. A bare word without `/` MUST still look only in `/bin`.

#### Scenario: A missing path is not looked up in /bin
- **GIVEN** a root holding `bin/hi.asm` and no file `x/hi`
- **WHEN** the operator enters `x/hi`
- **THEN** the shell prints `x/hi: No such file or directory`

#### Scenario: A directory path is refused
- **WHEN** the operator enters `./bin`
- **THEN** the shell prints `./bin: Is a directory`

#### Scenario: A path aimed at ROM is refused
- **GIVEN** a root holding `bad.asm` with `* = $F000`
- **WHEN** the operator enters `./bad.asm`
- **THEN** the shell prints `./bad.asm: writes firmware at $F000`

#### Scenario: A bare name still means /bin
- **GIVEN** a root holding `hi.asm` and no `bin/hi` or `bin/hi.asm`
- **WHEN** the operator enters `hi.asm`
- **THEN** the shell prints `hi.asm: command not found`

### Requirement: mon loads a file first
`mon path` MUST load the file at `path`, resolved from the current directory, before entering the monitor: a `.asm` file assembled at its origin, any other file as a binary whose first two bytes are its load address. It MUST print the load address as `$XXXX` and MUST NOT run the program. A file that cannot load MUST print `mon: <path>: <reason>` and stay at the shell.

#### Scenario: Load a program into the monitor
- **GIVEN** `hi.asm` in the current directory with `* = $A100`
- **WHEN** the operator enters `mon hi.asm`
- **THEN** the screen shows `$A100` and the monitor prompt `* `
- **AND** `A100.A101` holds the assembled bytes

#### Scenario: A file that cannot load stays in the shell
- **WHEN** the operator enters `mon nope.asm`
- **THEN** the shell prints `mon: nope.asm: No such file or directory` and prompts again
