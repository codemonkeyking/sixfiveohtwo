# bin-tools Specification

## Purpose

Small programs in `/bin` that copy files, show their start, count what is in them and find text in them, alone or in a pipeline.

## Requirements

### Requirement: cp copies files exactly
`cp src dst` MUST make `dst` a file with the same bytes as `src`, replacing a file at `dst`. When `dst` is a directory, the copy MUST go into it under the name of `src`.

#### Scenario: Copy a binary file
- **GIVEN** a file `a` that holds each byte value from `$00` to `$FF`
- **WHEN** the operator enters `cp a b`
- **THEN** the host file `b` holds the same 256 bytes

#### Scenario: Copy into a directory
- **GIVEN** the file `a.txt` and the directory `docs`
- **WHEN** the operator enters `cp a.txt docs`
- **THEN** `docs/a.txt` holds the bytes of `a.txt`

#### Scenario: Copy a file onto itself
- **GIVEN** a file `a` that holds `xyz`
- **WHEN** the operator enters `cp a ./a`
- **THEN** `a` still holds `xyz`

### Requirement: cp copies several files into a directory
With more than two names, the last MUST be a directory, and `cp` MUST copy each of the others into it. Otherwise it MUST print `cp: <dst>: Not a directory` and copy nothing.

#### Scenario: Wildcard
- **GIVEN** `a.txt`, `b.txt` and the directory `docs`
- **WHEN** the operator enters `cp *.txt docs`
- **THEN** `docs` holds `a.txt` and `b.txt`

#### Scenario: The last name is a file
- **GIVEN** the files `a`, `b` and `c`
- **WHEN** the operator enters `cp a b c`
- **THEN** the screen shows `cp: c: Not a directory`
- **AND** `c` is unchanged

### Requirement: cp reports what it cannot copy
A file that cannot be copied MUST print `cp: <src>: <message>`, leave the destination as it was, and not stop the files after it. With fewer than two names `cp` MUST print `cp: missing operand`.

#### Scenario: A missing file
- **GIVEN** a file `b`
- **WHEN** the operator enters `cp nope b`
- **THEN** the screen shows `cp: nope: No such file or directory`
- **AND** `b` is unchanged

#### Scenario: A directory
- **GIVEN** the directory `src`
- **WHEN** the operator enters `cp src dst`
- **THEN** the screen shows `cp: src: Is a directory`

### Requirement: head prints the first lines
`head [-n count] [file...]` MUST print the first `count` lines of each file, or 10 without `-n`. A `count` that is not a number from 0 to 65535 MUST print `usage: head [-n count] [file...]`. With several files, each MUST come after a line `==> <file> <==`.

#### Scenario: Ten lines
- **GIVEN** a file `long.txt` of 40 lines
- **WHEN** the operator enters `head long.txt`
- **THEN** the screen shows lines 1 to 10 and not line 11

#### Scenario: In a pipeline
- **GIVEN** a file `long.txt` of 40 lines
- **WHEN** the operator enters `cat long.txt | head -n 2`
- **THEN** the screen shows lines 1 and 2 only

### Requirement: wc counts lines, words and bytes
`wc [-lwc] [file...]` MUST print for each file the number of LF bytes, words and bytes, each in eight columns, then the name. Options MUST limit it to the counts they name, in that order. With several files a line named `total` MUST follow. Counts MUST be right up to 16,777,215.

#### Scenario: One file
- **GIVEN** a file `a` that holds `one two` LF `three` LF
- **WHEN** the operator enters `wc a`
- **THEN** the screen shows `       2       3      14 a`

#### Scenario: Count names
- **GIVEN** a directory `docs` that holds three files
- **WHEN** the operator enters `ls docs | wc -l`
- **THEN** the screen shows `       3`

#### Scenario: Several files
- **GIVEN** `a` with 2 lines and `b` with 3
- **WHEN** the operator enters `wc -l a b`
- **THEN** the last line is `       5 total`

### Requirement: grep prints the lines that hold a text
`grep [-inv] text [file...]` MUST print each line that contains `text`, which has no special characters. With several files, the name and `:` MUST come before each line. `-i` MUST ignore the case of ASCII letters, `-n` MUST print the line's number and `:` before it, and `-v` MUST print the lines without the text. Without a text it MUST print `usage: grep [-inv] text [file...]`.

#### Scenario: Several files
- **GIVEN** `a.asm` with the line `  JSR KCOUT` and `b.asm` without it
- **WHEN** the operator enters `grep KCOUT a.asm b.asm`
- **THEN** the screen shows `a.asm:  JSR KCOUT` and no line of `b.asm`

#### Scenario: Options together
- **GIVEN** a file `a` with the lines `One`, `two` and `ONE`
- **WHEN** the operator enters `grep -in one a`
- **THEN** the screen shows `1:One` and `3:ONE`

#### Scenario: A dot is a dot
- **GIVEN** a file `a` with the lines `a.b` and `axb`
- **WHEN** the operator enters `grep a.b a`
- **THEN** the screen shows `a.b` only

### Requirement: grep reports a miss in its exit status
`grep` MUST end with exit status 0 when it printed a line, 1 when it printed none, and 2 after an error.

#### Scenario: Nothing found
- **GIVEN** a file `a` without the text `zzz`
- **WHEN** the operator enters `grep zzz a`
- **THEN** nothing is printed and the exit status byte is 1 when the program returns

### Requirement: The tools read standard input
Without a file, `head`, `wc` and `grep` MUST read standard input to its end, and `wc` MUST print no name. A missing file MUST print `<tool>: <file>: No such file or directory`, and the files after it MUST still be read.

#### Scenario: grep in a pipeline
- **GIVEN** a directory that holds `a.asm` and `b.c`
- **WHEN** the operator enters `ls | grep .asm`
- **THEN** the screen shows `a.asm` and not `b.c`

#### Scenario: A missing file among others
- **GIVEN** a file `a` of one line and no file `nope`
- **WHEN** the operator enters `wc -l nope a`
- **THEN** the screen shows `wc: nope: No such file or directory` and then the count of `a`

### Requirement: abc turns abc notation into tables for tune.h
`abc file` MUST print, for each tune of the file, the ticks of a unit and a table for each voice as C, or as `asm` source with `-s`. The unit MUST be the longest that all lengths are a multiple of. What it does not know MUST be an error with the file and line.

#### Scenario: A tune with a key and a repeat
- **WHEN** a tune in G major has `|: F2 G/A/ :|`
- **THEN** the table has F sharp, G and A with lengths 4, 1 and 1, twice

#### Scenario: Not abc
- **WHEN** a line of notes has `$`
- **THEN** `abc` prints the file, the line and the character, and its status is 1

### Requirement: sort puts lines in order
`sort [-nru] [file...]` MUST print the lines of all files, or of standard input, ordered by their bytes. `-n` MUST order by the whole number, of any length and with an optional minus, that a line starts with, and lines without one as 0. `-r` MUST turn the order, and `-u` MUST print only the first of lines that compare as the same. Lines that compare as the same MUST stay as they came. After an error nothing MUST be sorted, and the exit status MUST be 2.

#### Scenario: Numbers in a pipe
- **GIVEN** a file `n` with the lines `10 b`, `9 a` and `10 b`
- **WHEN** the operator enters `cat n | sort -nu`
- **THEN** `9 a` and `10 b` are printed

### Requirement: diff tells what changed
`diff old new` MUST print the changes that turn `old` into `new`, each with its line numbers and `a`, `c` or `d`, its old lines after `< ` and its new lines after `> `. With files that differ in few lines the changes MUST be the fewest possible. A last line without a new line at its end MUST differ from one with it and MUST be told. `-q` MUST print only that the files differ. The exit status MUST be 0 when they are the same, 1 when they differ and 2 after an error.

#### Scenario: A line changed
- **GIVEN** `old` with the lines `a b c` and `new` with the lines `a B c`
- **WHEN** the operator enters `diff old new`
- **THEN** `2c2`, `< b`, `---` and `> B` are printed

#### Scenario: Nothing changed
- **WHEN** the operator enters `diff old old && echo same`
- **THEN** `same` is printed

### Requirement: abc knows the notation of a tune
`abc` MUST know the fields `X`, `T`, `M`, `L`, `Q`, `K` and `V`, key signatures with their modes, accidentals up to the bar, octaves, lengths, broken rhythm, ties, tuplets, rests, repeats and first and second endings.

#### Scenario: An accidental ends at the bar
- **WHEN** a tune in C major has `^F F | F`
- **THEN** the table has F sharp, F sharp and F

### Requirement: abc leaves out what a voice cannot play
`abc` MUST skip chord names, decorations, grace notes and words. Of a chord it MUST take the first note.

#### Scenario: A chord with its name
- **WHEN** a tune in C major has `"C"[CEG]`
- **THEN** the table has one note, C
