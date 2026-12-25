# Spec Delta

## ADDED Requirements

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
A line `NAME=value` MUST set a variable, for a name of letters, digits and `_` that does not start with a digit, and `NAME=` MUST remove it. `$NAME` anywhere in a line MUST be replaced by the value before wildcards and redirects are read, and by nothing when there is no such variable. A `$` before anything else MUST stay. Variables MUST last until the machine starts again and share 254 bytes; one that does not fit MUST print `no room for variables` and change nothing.

#### Scenario: A path in a variable
- **WHEN** the operator enters `D=/bin` and then `ls $D/s*.asm`
- **THEN** the names in `/bin` that start with `s` and end in `.asm` are listed

#### Scenario: A plain dollar sign
- **WHEN** the operator enters `echo 5$ $ $NONE.`
- **THEN** the program gets `5$ $ .`

### Requirement: sh runs a file of commands
`sh file` MUST run each line of the file as if it was typed, without showing it, and MUST go on after a line that fails. From a `#` at the start of a word, the rest of a line MUST be ignored. `exit` MUST end only the script. A script MAY run another, up to four deep, and MAY change the directory. Ctrl+C and a program that crashes MUST end all of them. A line over 254 characters MUST end them with `line too long`.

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

## MODIFIED Requirements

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
