# Spec Delta

## ADDED Requirements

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

### Requirement: Wildcards leave out names a line cannot hold
A name that starts with `.` MUST match only a pattern whose last part starts with `.`. A name that holds a space, and the names `<`, `>` and `|`, MUST never match, since the shell would not read them back as one word.

#### Scenario: Hidden names
- **GIVEN** a root holding `.hidden` and `a`
- **WHEN** the operator enters `echo *`
- **THEN** `.hidden` is not printed

#### Scenario: A name with a space is not split
- **GIVEN** a directory `d` holding the files `a b`, `a` and `c`
- **WHEN** the operator enters `rm d/*`
- **THEN** `a b` is still there and `a` and `c` are gone
- **AND** no error is printed

### Requirement: A line that is too long after expansion runs nothing
When the expanded line has more than 254 characters or more than 127 words, the shell MUST print `too many arguments` and run no part of it. When a program must first be built in the machine and its line does not fit the queue, the shell MUST print the same message and not build it.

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
