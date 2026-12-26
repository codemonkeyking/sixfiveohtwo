# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Variables
A line `NAME=value` MUST set a variable, for a name of letters, digits and `_` that does not start with a digit, and `NAME=` MUST remove it. `$NAME` anywhere in a line MUST be replaced by the value before wildcards and redirects are read, and by nothing when there is no such variable. Any other `$` MUST stay, unless it starts a special parameter. Variables MUST last until the machine starts again and share 254 bytes; one that does not fit MUST print `no room for variables` and change nothing.

#### Scenario: A path in a variable
- **WHEN** the operator enters `D=/bin` and then `ls $D/s*.asm`
- **THEN** the names in `/bin` that start with `s` and end in `.asm` are listed

#### Scenario: A plain dollar sign
- **WHEN** the operator enters `echo 5$ $ $$ $NONE.`
- **THEN** the program gets `5$ $ $$ .`

### Requirement: sh runs a file of commands
`sh file` MUST run each line of the file as if it was typed, without showing it, and MUST go on after a line that fails. Words after the file MUST be the script's arguments. From a `#` at the start of a word, the rest of a line MUST be ignored. `exit` MUST end only the script. A script MAY run another, up to four deep, and MAY change the directory. Ctrl+C and a program that crashes MUST end all of them. A line over 254 characters MUST end them with `line too long`.

#### Scenario: Three lines
- **GIVEN** a file `go` with the lines `# a test`, `mkdir d` and `cd d # there`
- **WHEN** the operator enters `sh go`
- **THEN** the directory `d` exists and the prompt is `/d$ `

#### Scenario: A failing line
- **GIVEN** a file `go` with the lines `cat nope` and `ls`
- **WHEN** the operator enters `sh go`
- **THEN** the error for `nope` is printed and then the files are listed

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
