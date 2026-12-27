# Spec Delta

## ADDED Requirements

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

## REMOVED Requirements

### Requirement: Wildcards leave out names a line cannot hold
**Reason**: Quotes let a line hold names with spaces and names such as `<`.
**Migration**: "Wildcards and unusual names" replaces it. A script that relied on such names being skipped has to name its files.

## MODIFIED Requirements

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

### Requirement: The shell runs queued command lines
A program MUST be able to queue command lines (up to 16, 79 characters each) through a syscall, and the queue MUST be held in the machine's own memory (an aux bank), not by the host. The syscall MUST fail with `EFBIG` and leave the queue unchanged when the queue is full or the line is too long. When the program returns, the shell MUST echo and run each queued line in order as if typed, with redirection and pipes. The shell MUST discard the rest of the queue after a line that ends with an error or a nonzero status, and MUST print a prompt after the last one.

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

