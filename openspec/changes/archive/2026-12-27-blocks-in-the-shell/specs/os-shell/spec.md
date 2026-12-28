# Spec Delta

## ADDED Requirements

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
