# os-shell Specification

## Purpose

A small Linux-style shell, `/bin/sh`: a prompt with the current directory, redirects and pipes, `cd`, `mon`, `sh` and `exit` built in, and every other command, `ls` and `cat` among them, loaded from `/bin`.

## Requirements

### Requirement: The shell prompts with the current directory
The shell MUST print the absolute current directory followed by `$ ` and read one line with the cursor. Words MUST be separated by spaces. An empty line MUST print a new prompt. The prompt MUST start on a new row.

#### Scenario: Prompt at the root
- **WHEN** `six -root dir` boots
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

### Requirement: ls hides names that start with a dot
When `ls` lists a directory, it MUST leave out the names that start with `.` unless `-a` is given, on the screen, with `-l`, and into a file or a pipe. Hidden names MUST NOT count for the columns. `-a` and `-l` MAY be joined as `-la` or `-al`. A path that names a hidden file or directory MUST be listed without `-a`.

#### Scenario: Hidden names
- **GIVEN** a directory `d` holding `.x`, `a` and `b`
- **WHEN** the operator enters `ls d`
- **THEN** the shell prints `a  b`

#### Scenario: All names
- **GIVEN** the same directory
- **WHEN** the operator enters `ls -a d`
- **THEN** the shell prints `.x  a   b`

#### Scenario: A hidden file by name
- **GIVEN** the same directory
- **WHEN** the operator enters `ls d/.x`
- **THEN** the shell prints `d/.x`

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

### Requirement: Other commands load from /bin
A command that is not built in MUST run `/bin/<name>` when that file exists, otherwise `/bin/<name>.asm`, and otherwise `/bin/<name>.c`. A binary's first two bytes MUST be its little-endian load address and the rest MUST load there. A `.asm` program MUST be assembled at its origin, as `RUN` does. A `.c` program MUST be compiled with the `six` target and loaded as a binary. A missing command MUST print `<name>: command not found`.

#### Scenario: Run an assembly program from /bin
- **GIVEN** a root holding `bin/hello.asm` that prints `HELLO` with COUT and returns
- **WHEN** the operator enters `hello`
- **THEN** the screen shows `HELLO`
- **AND** a new prompt follows

#### Scenario: A binary in /bin takes precedence
- **GIVEN** a root holding both `bin/hi` (a binary loading at `$A000`) and `bin/hi.asm`
- **WHEN** the operator enters `hi`
- **THEN** the binary runs

#### Scenario: Assembly takes precedence over C
- **GIVEN** a root holding both `bin/hi.asm` and `bin/hi.c`
- **WHEN** the operator enters `hi`
- **THEN** the assembly program runs

#### Scenario: Run a C program from /bin
- **GIVEN** a root holding only `bin/cecho.c`
- **WHEN** the operator enters `cecho one`
- **THEN** the C program runs and the screen shows its output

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
A command word that contains `/` MUST run the file at that path, resolved from the current directory, without searching `/bin`. A path ending in `.asm` MUST be assembled at its origin, with `.include` resolved from that file's directory. A path ending in `.c` MUST be compiled with the `six` target, with `#include "..."` resolved from that file's directory, and loaded as a binary. Any other path MUST load as a binary whose first two bytes are its load address.

#### Scenario: Run an assembly file by relative path
- **GIVEN** a root holding `games/hi.asm`, which prints `HI` with COUT and returns
- **WHEN** the operator enters `cd games` and then `./hi.asm`
- **THEN** the screen shows `HI`
- **AND** a new prompt `/games$ ` follows

#### Scenario: Run a binary by absolute path with arguments
- **GIVEN** a root holding `tools/echo`, a binary that prints its argument text
- **WHEN** the operator enters `/tools/echo one two`
- **THEN** the screen shows `one two`

#### Scenario: Run a C file by path
- **GIVEN** the root `examples/`
- **WHEN** the operator enters `./hello.c`
- **THEN** the screen shows `HELLO`
- **AND** a new prompt `/$ ` follows

### Requirement: A program can draw frames with BRK
While a `/bin` or path program runs, each BRK MUST show the page, latch a pending key in `KEYLAT`, and continue after the BRK. A key the program leaves latched MUST be cleared before the next prompt.

#### Scenario: life runs until a key
- **GIVEN** the root `examples/`
- **WHEN** the operator enters `./life.asm`
- **THEN** generations draw and no prompt appears
- **WHEN** the operator presses a key
- **THEN** the shell prompt `/$ ` returns

### Requirement: A stopped program returns to the shell
Ctrl+C during a program MUST stop it and print `<name>: interrupted`. A program that reaches an unknown opcode MUST stop and print `<name>: stopped at $<pc> (unknown)`. Either way the shell MUST discard the queued lines and prompt again, and the session MUST stay open.

#### Scenario: Ctrl+C stops a framed program
- **GIVEN** `bin/frames.asm`, which BRKs once per frame until a key is latched
- **WHEN** the operator enters `frames` and presses Ctrl+C
- **THEN** the shell prints `frames: interrupted` and prompts again

#### Scenario: An unknown opcode stops a program
- **GIVEN** `bin/crash`, a binary at `$A000` holding `EA 02`
- **WHEN** the operator enters `crash`
- **THEN** the shell prints `crash: stopped at $A001 (unknown)` and prompts again

#### Scenario: The queue does not go on
- **GIVEN** a program that queues `frames` and `echo two`
- **WHEN** the operator runs it, presses Ctrl+C in `frames` and enters `echo ok`
- **THEN** `ok` is printed and `echo two` does not run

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
For built-ins, `/bin` programs and paths, `> file` MUST create or truncate `file` and send the command's output there, `>> file` MUST create it or add to its end, and `< file` MUST take the command's key input from `file`. Each operator and its path MUST be separate words. The shell MUST remove both words before running the command, so a program's argument text does not contain them.

#### Scenario: ls into a file
- **GIVEN** a root holding only the directory `bin`
- **WHEN** the operator enters `ls > list.txt`
- **THEN** the host file `list.txt` holds `bin/` followed by LF
- **AND** the screen shows only the next prompt

#### Scenario: A program does not see the redirect words
- **GIVEN** `/bin/echo` prints its argument text
- **WHEN** the operator enters `echo hi > out.txt`
- **THEN** the host file `out.txt` holds `hi` followed by LF

#### Scenario: Append
- **GIVEN** a file `log` holding `a` and LF
- **WHEN** the operator enters `echo b >> log`
- **THEN** `log` holds `a` and `b`, each with LF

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

### Requirement: The shell parses pipelines and redirects in 6502 code
The shell MUST split a typed line at `|` words and take `<` and `>` with their paths in 6502 code, without asking the host to parse the line. A line with no operator MUST run exactly as before. The host MUST be asked only to open and close each stage's redirected or piped streams. The stage list MUST live where a program loaded by an earlier stage cannot overwrite it. Every error message of the existing redirect and pipe requirements MUST be unchanged.

#### Scenario: A three-stage pipeline still runs
- **GIVEN** a file `a` holding `xyz`
- **WHEN** the operator enters `cat a | cat | cat > b`
- **THEN** the host file `b` holds `xyz`

#### Scenario: A program cannot break the stage list
- **GIVEN** a first-stage program that writes over `$0200`–`$09FF` and main RAM from `$0A00`
- **WHEN** the operator enters `thrash | more`
- **THEN** `more` still runs as the second stage

#### Scenario: Bad lines print the same messages
- **WHEN** the operator enters `ls |`, `ls >`, `ls > a > b`, or `ls | cat < a`
- **THEN** the shell prints `missing command near |`, `missing file after >`, `too many redirects`, and `misplaced redirect`, and runs nothing

### Requirement: clear blanks the screen
`clear` MUST set palette slot 0 to opaque black and slot 15 to opaque white, MUST restore the hires palette slots 16-255 to their boot gray ramp (slot `i` is `i i i FF`), blank the text page, and show the next prompt on row 0 in white (15) on black (0). Later prompts MUST use the shell color again. While output is redirected to a file or a pipe, `clear` MUST write nothing and leave the screen and palette unchanged.

#### Scenario: Clear after output
- **GIVEN** the screen shows the output of `ls`
- **WHEN** the operator enters `clear`
- **THEN** the screen is blank except for the prompt `/$ ` on row 0

#### Scenario: Redirected clear
- **WHEN** the operator enters `clear > out.txt`
- **THEN** `out.txt` is empty
- **AND** the screen is not cleared

#### Scenario: Colors reset
- **GIVEN** a program redefined palette slots 0 and 15
- **WHEN** the operator enters `clear`
- **THEN** slot 0 is `00 00 00 FF`, slot 15 is `FF FF FF FF`, and slot 200 is `C8 C8 C8 FF`
- **AND** the prompt on row 0 uses color `$F0`

### Requirement: An assembly include can start at the root
When the shell assembles an `.asm` file, an `.include` path that starts with `/` MUST resolve from the mounted root, not from the host's file system. Any other `.include` path MUST still resolve from the including file's directory.

#### Scenario: An include from the root
- **GIVEN** a root holding `lib/hi.asm`, which prints `HI`, and `a/b/run.asm`, which includes `"/lib/hi.asm"`
- **WHEN** the operator enters `./a/b/run.asm`
- **THEN** the screen shows `HI`

#### Scenario: A root include cannot leave the root
- **GIVEN** `run.asm` includes `"/../outside.asm"`
- **WHEN** the operator enters `./run.asm`
- **THEN** it fails to assemble and nothing outside the root is read

### Requirement: The shell runs queued command lines
A program MUST be able to queue command lines (up to 16, 79 characters each) through a syscall. The syscall MUST fail with `EFBIG` and leave the queue unchanged when the queue is full or the line is too long. When the program returns, the shell MUST echo and run each queued line in order as if typed, with redirection and pipes. The shell MUST discard the rest of the queue after a line that ends with an error or a nonzero status, and MUST print a prompt after the last one.

#### Scenario: Two lines run
- **GIVEN** a program that queues `echo one` and `echo two`
- **WHEN** it returns
- **THEN** the screen shows both echoed lines and `one` and `two`

#### Scenario: A failure stops the queue
- **GIVEN** a queue of `nosuch` then `echo two`
- **WHEN** the shell runs it
- **THEN** it prints the `nosuch` error and does not run `echo two`

#### Scenario: The queue is full
- **GIVEN** 16 queued lines
- **WHEN** a program queues a 17th
- **THEN** the call returns `EFBIG` and the 16 lines run unchanged

#### Scenario: A long line is refused
- **WHEN** a program queues a line of 80 characters
- **THEN** the call returns `EFBIG` and nothing is queued

#### Scenario: A nonzero exit status drops the queue
- **GIVEN** a queue holding `echo two` and a program that exits with status 1
- **WHEN** the program returns
- **THEN** `echo two` does not run and the exit status byte reads 0 at the next prompt

### Requirement: A program reports an exit status
The byte at `$AD` MUST be zero when a program starts. `exit(n)` in C MUST store the low byte of `n` there, and the shell MUST set it nonzero when it reports an error itself. At the next prompt the byte MUST be zero again, and `$?` holds the status.

#### Scenario: exit stops the queue
- **GIVEN** a queue of `fails` then `echo two`, where `fails` calls `exit(1)`
- **WHEN** the shell runs it
- **THEN** it does not run `echo two`

#### Scenario: exit sets the status
- **GIVEN** a program `fails` that calls `exit(3)`
- **WHEN** the operator enters `fails` and then `echo $?`
- **THEN** `3` is printed

### Requirement: Tab inserts spaces in the line editor
When the operator presses Tab (`$09`) in a line typed to a command, such as `cat > file`, the shell MUST insert 1 to 4 spaces, up to the next column of the line that is a multiple of 4, and echo them. It MUST NOT insert a `$09` byte. When the line cannot hold the spaces (254 characters), the Tab MUST be ignored.

#### Scenario: Tab at the start of a line
- **GIVEN** `cat > n.txt` reads typed lines
- **WHEN** the operator presses Tab, then types `hello`, Return and Ctrl+D
- **THEN** `n.txt` holds `    hello`

#### Scenario: Tab after one character
- **GIVEN** `cat > n.txt` reads typed lines
- **WHEN** the operator types `a`, Tab, `b`, Return and Ctrl+D
- **THEN** `n.txt` holds `a   b`

#### Scenario: Tab near the buffer limit
- **GIVEN** `cat > n.txt` reads typed lines, and 253 characters are typed
- **WHEN** the operator presses Tab
- **THEN** the line stays at 253 characters

### Requirement: The machine boots the shell from /bin/sh
Booting with a mounted root MUST load `/bin/sh` (an image, else `/bin/sh.asm`) to `$BB00`–`$CFFF` and jump to it, and the prompt MUST appear as before. The part at `$BB00`–`$C7FF` MUST stay resident while programs run, and a program MUST return to it with RTS. `SHELL` `$D91E`, `SHABORT` `$D921` and `SHWARM` `$D924` MUST keep their addresses and reach the shell's entries.

#### Scenario: Boot loads the shell
- **GIVEN** a root holding `bin/sh.asm`
- **WHEN** `six -root dir` boots
- **THEN** the screen shows the prompt `/$ `
- **AND** `$BB00` holds a `JMP`

### Requirement: Without a shell the monitor starts
Booting with a mounted root that has no loadable `/bin/sh` MUST print `no /bin/sh`, followed by the load error when the file is there but cannot be loaded, and start the hex monitor. The monitor's `X` and `Q` MUST leave the session open at the monitor prompt while no shell is loaded.

#### Scenario: No /bin/sh
- **GIVEN** a root with no `bin/sh` and no `bin/sh.asm`
- **WHEN** the machine boots
- **THEN** the screen shows `no /bin/sh` and the monitor prompt `* `

#### Scenario: A broken /bin/sh
- **GIVEN** a `bin/sh.asm` that does not assemble
- **WHEN** the machine boots
- **THEN** the screen shows its error and the monitor prompt `* `

### Requirement: Programs cannot overwrite the shell
A program image or a host-built source MUST NOT write `$BB00`–`$C7FF`; the loader and the host MUST refuse it with `ENOEXEC` and `writes shell memory at $XXXX`, leaving memory unchanged. Only the boot load of `/bin/sh` MAY write that region.

#### Scenario: A program aimed at the shell region
- **WHEN** the operator runs a program whose image starts at `$BB00`
- **THEN** the shell shows `writes shell memory at $BB00` and keeps running

### Requirement: sleep pauses for whole seconds
`sleep n` MUST return to the prompt after `n` seconds of the cycle clock, for a decimal `n` from 0 through 255, and MUST keep keys typed meanwhile for the shell. Any other argument, or none, MUST print `usage: sleep seconds` and report a nonzero exit status.

#### Scenario: Sleep two seconds
- **WHEN** the operator enters `sleep 2`
- **THEN** the prompt returns after at least 2046000 cycles
- **AND** nothing is printed

#### Scenario: Typed ahead
- **WHEN** the operator enters `sleep 1` and types `ls` and Return before it ends
- **THEN** `ls` runs after the sleep

#### Scenario: Bad argument
- **WHEN** the operator enters `sleep 256` or `sleep x`
- **THEN** the shell prints `usage: sleep seconds`

### Requirement: Wildcards expand to matching names
The shell MUST replace a word whose last path part holds `*` or `?` with the names in that directory that match, in name order and separated by spaces, before it runs any part of the line. `*` MUST match any run of characters, also none, and `?` exactly one. A directory typed before the pattern MUST stand before each name. The command word, built-ins, programs, every stage of a pipeline and queued lines MUST all be expanded.

#### Scenario: All files of a kind
- **GIVEN** a root holding `a.asm`, `b.asm` and `c.txt`
- **WHEN** the operator enters `echo *.asm`
- **THEN** the shell prints `a.asm b.asm`

#### Scenario: One character
- **GIVEN** a root holding `a1`, `a2` and `a10`
- **WHEN** the operator enters `echo a?`
- **THEN** the shell prints `a1 a2`

#### Scenario: A pattern in a directory
- **GIVEN** a directory `src` holding `a.c`, `b.c` and `b.h`
- **WHEN** the operator enters `rm src/*.c`
- **THEN** `src` holds only `b.h`

#### Scenario: Every stage expands before the first runs
- **GIVEN** a root holding `a.txt` and `b.txt`, with the text `1` and `2`
- **WHEN** the operator enters `cat *.txt | cat > all.txt`
- **THEN** `all.txt` holds `1` and `2`

### Requirement: A pattern that matches nothing stays as typed
A word whose pattern matches no name, or whose directory cannot be read, MUST reach the command as it was typed.

#### Scenario: No match
- **GIVEN** a root with no `.o` file
- **WHEN** the operator enters `rm *.o`
- **THEN** the shell prints `rm: *.o: No such file or directory`

### Requirement: A line that is too long after expansion runs nothing
When the expanded line has more than 254 characters or more than 127 words, the shell MUST print `too many arguments` and run no part of it.

#### Scenario: Too many files
- **GIVEN** a directory `d` holding 60 files with names of 8 characters
- **WHEN** the operator enters `rm d/*`
- **THEN** the shell prints `too many arguments`
- **AND** all 60 files are still there

### Requirement: A line holds more than eight words
The shell MUST pass every word of a line of up to 254 characters to its command, up to 127 words.

#### Scenario: Ten files
- **GIVEN** a root holding the files `f0` to `f9`
- **WHEN** the operator enters `rm f0 f1 f2 f3 f4 f5 f6 f7 f8 f9`
- **THEN** all ten are gone

### Requirement: A redirect takes no wildcard
A path after `<` or `>` that holds `*` or `?` MUST print `misplaced wildcard`, and no part of the line MUST run.

#### Scenario: A pattern as the output
- **WHEN** the operator enters `ls > *.txt`
- **THEN** the shell prints `misplaced wildcard`
- **AND** no file is created

### Requirement: ls lists several paths
With more than one path, `ls` MUST print the names of the files first, in the order given, in columns on the screen as for a directory. It MUST then print each directory as a line with its path and `:`, followed by its listing. A path that does not exist MUST print its error, and the rest MUST go on. With `-l` each entry MUST be on a line of its own.

#### Scenario: Files in columns
- **GIVEN** a root holding `a.asm`, `b.asm` and `c.txt`
- **WHEN** the operator enters `ls *.asm`
- **THEN** the shell prints the single line `a.asm  b.asm`

#### Scenario: Files, then directories
- **GIVEN** a root holding the file `z` and the directory `d` with the file `x`
- **WHEN** the operator enters `ls d z`
- **THEN** the shell prints `z`, `d:` and `x`, each on a line

### Requirement: The output file cannot be read
While a command's output goes to a file, opening that file for reading MUST fail. `cat` MUST print `cat: <file>: File is the output` and continue with the next file.

#### Scenario: cat of everything into a file that exists
- **GIVEN** a root holding `a` with the text `1` and an old file `all`
- **WHEN** the operator enters `cat a all > all`
- **THEN** the command ends
- **AND** `all` holds `1` and the message

### Requirement: The shell has a part that programs may overwrite
The part of the shell at `$C800`–`$CFFF` MUST be free for a program to overwrite while it runs, and every command MUST work at the next prompt, also after the program was stopped or its load failed. What a program leaves there need not survive the return to the prompt.

#### Scenario: A program fills the stack area
- **GIVEN** a program that writes every byte of `$C800`–`$CFFF` and returns
- **WHEN** the operator runs it, and then `ls *.asm`
- **THEN** the matching names are listed

#### Scenario: A stopped program
- **GIVEN** a program that writes every byte of `$C800`–`$CFFF` and then stops on an unknown opcode
- **WHEN** the operator types `ls` at the next prompt
- **THEN** the directory is listed

### Requirement: Tab completes names at the prompt
Tab at the prompt MUST complete the word left of the cursor as far as all matching names agree. The first word of a command, without a slash, MUST match built-ins and the programs of `/bin` without their `.asm` or `.c`; any other word MUST match the files of its directory. One match MUST be followed by a space, or by `/` for a directory. Names that start with a dot MUST match only a word that does, and names with a space never.

#### Scenario: One match
- **GIVEN** a root holding `notes.txt` and `src/`
- **WHEN** the operator types `cat no`, Tab
- **THEN** the line is `cat notes.txt `

#### Scenario: A command
- **GIVEN** `/bin/snake.c`
- **WHEN** the operator types `sn`, Tab
- **THEN** the line is `snake `

#### Scenario: A path
- **GIVEN** `src/asm/a.asm`, alone in its directories
- **WHEN** the operator types `cat s`, Tab, Tab, Tab
- **THEN** the line is `cat src/asm/a.asm `

### Requirement: Tab shows the choices
When several names match and none of them takes the word further, Tab MUST print the names in columns, then the prompt and the line again with the cursor where it was. A word that nothing matches MUST stay as it is, with nothing printed.

#### Scenario: Two files
- **GIVEN** a root holding `a1` and `a2`
- **WHEN** the operator types `cat a`, Tab
- **THEN** `a1` and `a2` are listed, and the row below shows `/$ cat a`

### Requirement: Variables
A line `NAME=value` MUST set a variable, for a name of letters, digits and `_` that does not start with a digit, and `NAME=` MUST remove it. `$NAME` anywhere in a line MUST be replaced by the value before wildcards and redirects are read, and by nothing when there is no such variable. Any other `$` MUST stay, unless it starts a special parameter. Variables MUST last until the machine starts again and share 254 bytes; one that does not fit MUST print `no room for variables` and change nothing.

#### Scenario: A path in a variable
- **WHEN** the operator enters `D=/bin` and then `ls $D/s*.asm`
- **THEN** the names in `/bin` that start with `s` and end in `.asm` are listed

#### Scenario: A plain dollar sign
- **WHEN** the operator enters `echo 5$ $ $$ $NONE.`
- **THEN** the program gets `5$ $ $$ .`

### Requirement: sh runs a file of commands
`sh file` MUST run each line of the file as if it was typed, without showing it, and MUST go on after a line that fails. Words after the file MUST be the script's arguments. From a `#` at the start of a word and outside quotes, the rest of a line MUST be ignored. `exit` MUST end only the script. A script MAY run another, up to four deep, and MAY change the directory. Ctrl+C and a program that crashes MUST end all of them. A line over 254 characters MUST end them with `line too long`.

#### Scenario: Three lines
- **GIVEN** a file `go` with the lines `# a test`, `mkdir d` and `cd d # there`
- **WHEN** the operator enters `sh go`
- **THEN** the directory `d` exists and the prompt is `/d$ `

#### Scenario: A failing line
- **GIVEN** a file `go` with the lines `cat nope` and `ls`
- **WHEN** the operator enters `sh go`
- **THEN** the error for `nope` is printed and then the files are listed

### Requirement: Earlier lines come back
Up MUST replace the typed line by the one entered before it, and again by older ones, for the last eight lines of up to 127 characters. Down MUST go forward again, to the line that was being typed. An empty line, and one equal to the line before it, MUST NOT be kept.

#### Scenario: Two lines back and one forward
- **GIVEN** the operator entered `cd /bin` and then `ls`
- **WHEN** they type `x`, Up, Up, Down, Down
- **THEN** the line was `ls`, `cd /bin`, `ls` and is `x` again

### Requirement: Editing inside the line
Left, Right, Home and End MUST move the cursor in the line. A typed character MUST go in at the cursor and Backspace MUST remove the one before it, and what follows MUST move. Return MUST enter the whole line from any place in it.

#### Scenario: Mend a word
- **WHEN** the operator types `sl`, Left, Backspace, End, `s`, Return
- **THEN** the shell runs `ls`

### Requirement: File commands are programs of /bin
`ls`, `cat`, `more`, `rm`, `mv`, `mkdir` and `clear` MUST be programs of `/bin`, found as any other command is. Only `cd`, `exit`, `mon` and `sh` MUST be built in.

#### Scenario: A root without them
- **GIVEN** a root that holds only `bin/sh.asm`
- **WHEN** the operator enters `ls`
- **THEN** the screen shows `ls: command not found`

#### Scenario: Replace a command
- **GIVEN** a root whose `bin/ls.asm` prints `MINE`
- **WHEN** the operator enters `ls`
- **THEN** the screen shows `MINE`

#### Scenario: Completion finds them once
- **GIVEN** the programs of `examples/bin`
- **WHEN** the operator types `mk`, Tab
- **THEN** the line is `mkdir `

### Requirement: A failed file command stops queued lines
A file command that reports an error MUST end with a nonzero exit status.

#### Scenario: rm of a missing file
- **GIVEN** a queue of `rm nope` then `echo two`
- **WHEN** the shell runs it
- **THEN** it prints `rm: nope: No such file or directory` and does not run `echo two`

### Requirement: more goes on to the next file
`more` with several files MUST go on to the next one after the last row of each, and count the rows across them.

#### Scenario: Two files
- **GIVEN** `a` of 20 short lines and `b` of 20 short lines
- **WHEN** the operator enters `more a b`
- **THEN** the screen shows the lines of `a`, lines 1 to 3 of `b` and `--More--`

### Requirement: The exit status of the last command
`$?` in a line MUST be replaced by the exit status of the last command, in decimal, and by `0` before the first one. For a program that is what it left at `$AD`, for a pipeline the status of the last stage that ran, and for a built-in or an assignment 0, or 1 when it fails. An empty line and a comment MUST leave it as it was.

#### Scenario: A program that fails
- **WHEN** the operator enters `grep zzz a.txt`, which matches nothing, and then `echo $?` twice
- **THEN** `1` and then `0` are printed

#### Scenario: The last stage counts
- **GIVEN** a file `a.txt` without `zzz`
- **WHEN** the operator enters `grep zzz a.txt | cat` and then `echo $?`
- **THEN** `0` is printed

#### Scenario: A failing built-in
- **WHEN** the operator enters `cd nope` and then `echo $?`
- **THEN** `1` is printed

### Requirement: The status of a command that did not run to its end
`$?` MUST be 127 after a command or path that does not exist, 126 after one that cannot be loaded, 130 after a program stopped by Ctrl+C, 132 after one that reached an unknown opcode, and 1 after a line the shell refuses.

#### Scenario: No such command
- **WHEN** the operator enters `nosuch`, an empty line and `echo $?`
- **THEN** `127` is printed

#### Scenario: A stopped program
- **WHEN** the operator stops a program with Ctrl+C and enters `echo $?`
- **THEN** `130` is printed

### Requirement: The status of a script and of queued lines
After `sh file`, `$?` MUST be the status of the last command of the script, 0 if it ran none, or 1 when the script cannot be read or has a line that is too long. `exit` in a script MUST leave it as it was. After queued lines it MUST be that of the last one that ran.

#### Scenario: A script passes its status on
- **GIVEN** a file `go` with the lines `nosuch` and `exit`
- **WHEN** the operator enters `sh go` and then `echo $?`
- **THEN** `127` is printed

#### Scenario: Queued lines
- **GIVEN** a program that queues `echo one` and `nosuch`
- **WHEN** the operator runs it and then enters `echo $?`
- **THEN** `127` is printed

### Requirement: The arguments of a script
In the lines of a script, `$1` to `$9` MUST be replaced by its arguments, `$#` by how many there are, `$*` and `$@` by all of them with a space between, and `$0` by the script's name as given to `sh`. An argument that was not given MUST be replaced by nothing. A digit after `$1` to `$9` MUST NOT count as part of the number.

#### Scenario: Two arguments
- **GIVEN** a file `go` with the line `echo $0 $# $2 $1 $3. $* $10`
- **WHEN** the operator enters `sh go a b`
- **THEN** `go 2 b a . a b a0` is printed

#### Scenario: Names from a wildcard
- **GIVEN** the files `a.txt` and `b.txt`, and a file `go` with the line `echo $#`
- **WHEN** the operator enters `sh go *.txt`
- **THEN** `2` is printed

### Requirement: Arguments belong to one script
Each running script MUST have its own arguments, and get them back when a script it runs ends. At the prompt `$0` MUST be `sh`, `$#` MUST be `0`, and the other arguments MUST be empty.

#### Scenario: A script runs another
- **GIVEN** a file `out` with the lines `sh in x` and `echo $1`, and a file `in` with the line `echo $1`
- **WHEN** the operator enters `sh out y`
- **THEN** `x` and then `y` are printed

#### Scenario: At the prompt
- **WHEN** the operator enters `echo $0 $#$1$*.`
- **THEN** `sh 0.` is printed

### Requirement: The last word of the previous command
`$_` in a line MUST be replaced by the last word of the command before it, taken after variables and wildcards are replaced and without redirects. It MUST be the command itself when that has no arguments, the last stage's in a pipeline, and nothing before the first command. Queued lines, assignments and empty lines MUST NOT change it. `$_` followed by a letter, a digit or `_` MUST stay the variable of that name.

#### Scenario: The same file again
- **WHEN** the operator enters `cat notes.txt` and then `wc $_`
- **THEN** `wc` counts `notes.txt`

#### Scenario: After a wildcard and a redirect
- **GIVEN** the files `a.txt` and `b.txt`
- **WHEN** the operator enters `cat *.txt > all` and then `echo $_`
- **THEN** `b.txt` is printed

#### Scenario: A command that queues lines
- **GIVEN** a program `q` that queues `echo one`
- **WHEN** the operator enters `q x` and then `echo $_`
- **THEN** `x` is printed

### Requirement: No background job
`$!` MUST be replaced by nothing, as the shell has no background jobs.

#### Scenario: Empty
- **WHEN** the operator enters `echo a$!b`
- **THEN** `ab` is printed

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

### Requirement: The host reports errors by number
When the host cannot find or open a file for the shell, it MUST report the error number and MUST NOT give its text: `IOBUF` MUST be empty after a failed `SYSEXEC` or `SYSLOAD`, and MUST hold only the path of a redirect that failed, or `pipe`. The shell MUST print the text that `SHERRT` has for the number. An error that a number cannot explain, such as one of the assembler, MUST still come as text in `IOBUF`.

#### Scenario: A path that does not exist
- **WHEN** a program calls `SYSLOAD` with the path `x/hi`, which does not exist
- **THEN** carry is set, A is 2 and `IOBUF` is empty

#### Scenario: The shell prints the text
- **WHEN** the operator enters `x/hi`, `mon ..` and `cat < nope.txt`
- **THEN** the shell prints `x/hi: No such file or directory`, `mon: ..: Is a directory` and `nope.txt: No such file or directory`

#### Scenario: An error of the assembler
- **GIVEN** a file `bad.asm` with the unknown mnemonic `LDQ`
- **WHEN** the operator enters `./bad.asm`
- **THEN** the shell prints `./bad.asm: unknown mnemonic: LDQ`

### Requirement: Quotes protect text
Between `'` and `'` every character MUST stand for itself. Between `"` and `"` this MUST hold for all but `$`, which starts a variable or special parameter as elsewhere. A word MAY have quoted and other parts, and the quotes MUST be removed. An empty pair alone MUST NOT be a word. A quote without its partner MUST print `missing` and the quote, and run nothing.

#### Scenario: A name with a space
- **GIVEN** a file `a b` with the text `1`
- **WHEN** the operator enters `cat 'a b'` or `cat a" "b`
- **THEN** `1` is printed

#### Scenario: Characters that mean something
- **WHEN** the operator enters `echo '$X *' "<" 'say "hi"'`
- **THEN** `$X * < say "hi"` is printed

#### Scenario: No partner
- **WHEN** the operator enters `echo it's`
- **THEN** the shell prints `missing '` and `$?` is 1

### Requirement: Values in double quotes
A value put in place of `$NAME` or a special parameter between `"` and `"` MUST be part of the word, with its spaces and without wildcards. `"$*"` MUST be one word of all arguments and `"$@"` one word for each.

#### Scenario: Pass the arguments on
- **GIVEN** a file `go` with the lines `sh n "$@"` and `sh n "$*"`, and a file `n` with the line `echo $#`
- **WHEN** the operator enters `sh go 'a b' c`
- **THEN** `2` and then `1` are printed

#### Scenario: A pattern as text
- **GIVEN** `X=*` was entered
- **WHEN** the operator enters `echo "$X"`
- **THEN** `*` is printed

### Requirement: Programs get quoted words whole
The text at `ARGPTR` MUST hold byte 1 for a space inside a word, a space between words, and all other characters as they are. The programs of `/bin` MUST take such a word as one argument with a space.

#### Scenario: Copy to a name with a space
- **WHEN** the operator enters `cp a 'b c'`
- **THEN** the file `b c` exists

### Requirement: Lists of commands
The words `&&`, `||` and `;` MUST separate the commands or pipelines of a line. The one after `;` MUST always run, the one after `&&` only when `$?` is 0 at that point, and the one after `||` only when it is not; both MUST have the same rank and be taken from left to right.

#### Scenario: After a success and a failure
- **WHEN** the operator enters `nosuch && echo a || echo b`
- **THEN** the error for `nosuch` and then `b` are printed

### Requirement: A command waits for the one before it
Each command of a line MUST be expanded when its turn comes. A script, or lines that a program queued, MUST end before the next command of the line runs. `exit` in a script MUST also drop the rest of its line, and a program stopped by Ctrl+C or a crash the rest of every line.

#### Scenario: Expanded in turn
- **GIVEN** a directory `d` with the file `x`
- **WHEN** the operator enters `cd d ; echo *`
- **THEN** `x` is printed

#### Scenario: After a script
- **GIVEN** a file `go` with the lines `echo in` and `exit ; echo no`
- **WHEN** the operator enters `sh go ; echo out`
- **THEN** `in` and `out` are printed

### Requirement: A list with a missing command
A `&&`, `||` or `;` with no command before it, or `&&` or `||` with nothing after it, MUST print `missing command near` and the operator, and drop the rest of the line. A `;` at the end MUST be allowed.

#### Scenario: Nothing after
- **WHEN** the operator enters `ls &&`
- **THEN** the shell prints `missing command near &&` and does not run `ls`

### Requirement: A line is expanded once
A line that the shell queues to build a program first MUST pass its arguments on as they were expanded.

#### Scenario: Text that looks like a pattern
- **GIVEN** a source `p.asm` that prints its arguments, and the tools in `/bin`
- **WHEN** the operator enters `./p.asm '*' 'a b'`
- **THEN** `* a b` is printed

### Requirement: Tab leaves the memory of programs alone
Tab at the prompt MUST leave `$0A00`–`$BAFF` as the last program left it.

#### Scenario: Look at it after Tab
- **GIVEN** a program that left `$42` at `$B900`
- **WHEN** the operator completes a name with Tab
- **THEN** `$B900` still holds `$42`

### Requirement: Wildcards and unusual names
A name that starts with `.` MUST match only a pattern whose last part starts with `.`. A name with a control character MUST never match. Every other name MUST match and reach the command as one word, also one with a space or the name `<`.

#### Scenario: Hidden names
- **GIVEN** a root holding `.hidden` and `a`
- **WHEN** the operator enters `echo *`
- **THEN** `.hidden` is not printed

#### Scenario: A name with a space is one word
- **GIVEN** a directory `d` holding the files `a b`, `a` and `c`
- **WHEN** the operator enters `rm d/*`
- **THEN** `d` is empty and no error is printed

### Requirement: Values with spaces
The value of `NAME=value` MAY hold spaces and special characters when they are quoted. It MUST then stay one word where `$NAME` is used, with those characters as text.

#### Scenario: A quoted value
- **WHEN** the operator enters `F='a b'` and then `cat $F`
- **THEN** the file `a b` is printed

### Requirement: A queued line may be hidden
The shell MUST run a queued line that starts with a space without showing it.

#### Scenario: The stages of cc
- **WHEN** `cc hi.c` queues its stages
- **THEN** none of their commands is shown

### Requirement: if chooses by an exit status
`if`, a command or list, `then`, commands, any number of `elif` with `then`, an optional `else`, and `fi` MUST run the commands after the first condition whose last exit status is 0, or those after `else`. The words MUST count only at the start of a command, on one line or on several lines of a script. Commands of a branch that is not taken MUST NOT run or be expanded. When no branch runs, the status MUST be 0.

#### Scenario: The second condition holds
- **GIVEN** a script `if grep a f ; then ls`, `elif grep b f ; then cat f`, `fi`, and a file `f` that holds `b`
- **WHEN** the operator runs it
- **THEN** `f` is printed and `ls` does not run

### Requirement: for repeats commands
`for name in words ; do`, commands, and `done` MUST run the commands once for each word, with the variable `name` set to it. The words MUST be expanded once, before the first round, so that wildcards, `$@` and quotes work. With no words the commands MUST NOT run. Loops and branches MAY be in each other, up to eight blocks and three loops.

#### Scenario: Files with a space in the name
- **GIVEN** the files `a.txt` and `b c.txt`
- **WHEN** the operator enters `for f in *.txt ; do echo $f ; done`
- **THEN** `a.txt` and `b c.txt` are printed, a line each

### Requirement: A block that is wrong ends the scripts
A word of a block in a wrong place MUST print `misplaced` and the word. A block that is still open at the end of its script, or of its line at the prompt, MUST print `missing fi` or `missing done`. Both MUST end all scripts and set the exit status to 1. A block MUST belong to the script that began it, and `exit`, Ctrl+C and a crash MUST drop it.

#### Scenario: No end
- **WHEN** the operator enters `if ls ; then ls`
- **THEN** both lists are printed, and then `missing fi`

### Requirement: A program run by path gets its arguments
A program that is run by its path MUST get its arguments as a `/bin` program does.

#### Scenario: Arguments of an assembly file
- **GIVEN** a root holding `args.asm`, which prints its argument text
- **WHEN** the operator enters `./args.asm one two`
- **THEN** the screen shows `one two`

### Requirement: The machine holds the queue of command lines
The queue of command lines MUST be held in the machine's own memory (an aux bank), not by the host.

#### Scenario: A queued line is in a bank
- **WHEN** a program queues `echo one`
- **THEN** an aux bank holds the text `echo one`
