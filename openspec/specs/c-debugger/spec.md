# c-debugger Specification

## Purpose

Lets a person in the shell watch a program by the lines of its source: stop it, step it, and see its calls and variables, with commands like those of `dbx`.

## Requirements

### Requirement: dbx opens a program with its source
`dbx file` MUST build the `.c` or `.asm` file, load it without running it, and show a prompt. It MUST write no file into the root.

#### Scenario: A C program
- **WHEN** the user enters `dbx prog.c`
- **THEN** a prompt `(dbx) ` appears and `prog.c` has not run

#### Scenario: A source with an error
- **WHEN** the source does not compile
- **THEN** `dbx` prints the first error of the tools and ends with status 1

#### Scenario: No source
- **WHEN** the file is an image, or does not exist
- **THEN** `dbx` says so and ends with status 1

### Requirement: A stop at a line
`stop at n` MUST stop the program each time before the code of line `n` of its source, and `stop at "file":n` before that of another file of the program. The stop MUST print the function, the line number and the text of the line.

#### Scenario: Stop at a line
- **WHEN** `stop at 12` and `run` are entered and the program reaches line 12
- **THEN** it stops before that line has any effect, and line 12 is printed with its number and function

#### Scenario: A line without code
- **WHEN** line 12 is a comment and line 13 has code
- **THEN** the stop is set at line 13, and `dbx` says so

#### Scenario: Behind the last code
- **WHEN** no line from `n` on has code
- **THEN** no stop is set, and the message has the number

### Requirement: A stop in a function
`stop in name` MUST stop the program at the first statement of that function, when its frame and parameters are in place.

#### Scenario: A function with a parameter
- **WHEN** the program stops in `add` after the call `add(1, 4)`
- **THEN** `print a` gives 1

#### Scenario: An unknown function
- **WHEN** the program has no function of that name
- **THEN** no stop is set, and the message has the name

### Requirement: Stops can be listed and taken away
`status` MUST list the stops with a number for each, and `delete n` MUST take one away.

#### Scenario: Delete a stop
- **WHEN** the only stop is deleted and the program is run
- **THEN** it runs to its end

### Requirement: run starts the program
`run` with optional arguments MUST start the program from a fresh load, as the shell would, and give it the keys while it runs. When it ends, `dbx` MUST print its exit status and prompt again. The stops MUST remain.

#### Scenario: Arguments
- **WHEN** `run a b` is entered
- **THEN** the `argc` of the program is 3

#### Scenario: Run again
- **WHEN** `run` is entered while a program is stopped
- **THEN** it starts from the beginning, with its globals as at any start

#### Scenario: A crash
- **WHEN** the program reaches an unknown opcode
- **THEN** `dbx` names the line and still shows calls and variables

### Requirement: cont goes on
`cont` MUST go on from a stop until the next stop or the end, as if the program had not stopped.

#### Scenario: A stop in a loop
- **WHEN** the program is stopped at a line of a loop and `cont` is entered
- **THEN** it stops at that line in the next round

#### Scenario: Nothing to go on with
- **WHEN** no program is stopped
- **THEN** `cont`, `step`, `next` and `where` say that the program is not running

### Requirement: step and next run a line
`step` MUST stop at the next line that runs, also inside a function of the source that the line calls. `next` MUST run such a call to its end. Neither MUST stop in the library.

#### Scenario: Step into a call
- **WHEN** the line calls `add` and `step` is entered
- **THEN** the program stops in `add`

#### Scenario: Next over a call
- **WHEN** the line calls `add` and `next` is entered
- **THEN** the program stops at the line that follows in the same function

#### Scenario: A stop inside the call
- **WHEN** `add` has a stop and `next` runs a line that calls it
- **THEN** the program stops in `add`

#### Scenario: Next in a function that calls itself
- **WHEN** `next` runs the line with the recursive call
- **THEN** the program stops in the same call as before, not in a deeper one

### Requirement: where shows the calls
`where` MUST list the functions that are active, the innermost first, each with its parameters, line and file. This MUST also be right for functions in segments, calls through pointers, and an interrupt handler.

#### Scenario: Two calls
- **WHEN** `main` calls `add(1, 4)` on line 9 and the program is stopped on line 3
- **THEN** `where` prints `add(a = 1, b = 4), line 3 in "p.c"` and then `main`, with line 9

#### Scenario: Another segment
- **WHEN** a function behind `#pragma paged` is called from main memory and stops
- **THEN** both are listed with their lines

### Requirement: print shows a variable
`print` MUST show the value of a variable that is in scope at the stop, or else of a global, as its type says. It MUST take `*`, `&`, `[n]`, `.` and `->`. The program MUST NOT be changed by it.

#### Scenario: Types
- **WHEN** `n` is an `int` of -3, `c` a `char` of 65, and `s` a `char*` to `hi`
- **THEN** `print` gives `n = -3`, `c = 65 'A'`, and for `s` its address and `"hi"`

#### Scenario: A struct and an array
- **WHEN** `print p` names a struct, or an array
- **THEN** its members or elements are shown in braces, and what is long is cut with `...`

#### Scenario: The inner of two names
- **WHEN** a block declares another `n` and the program is stopped in it
- **THEN** `print n` shows that of the block

#### Scenario: Not in scope
- **WHEN** no variable of that name can be seen
- **THEN** the message has the name

### Requirement: list shows the source
`list` MUST print ten lines around the stop, and the next ten when entered again. `list a,b` MUST print those lines.

#### Scenario: Lines by number
- **WHEN** `list 1,3` is entered
- **THEN** lines 1 to 3 are printed with their numbers

### Requirement: The program has the whole machine
The program MUST have the memory, banks, files and devices that it has without `dbx`, and print the same. The clock and the interval timer MUST stand still while it is stopped.

#### Scenario: A program that fills the memory
- **WHEN** a program that writes all the memory a program can use runs in `dbx` with a stop
- **THEN** its output is the same as without, and `dbx` still works

#### Scenario: A picture
- **WHEN** a program that draws in hires is stopped
- **THEN** the prompt is seen as text, and `cont` shows the picture again

### Requirement: Ctrl+C stops the program in dbx
Ctrl+C while the program runs MUST stop it where it is and show the prompt, from which `cont` goes on.

#### Scenario: An endless loop
- **WHEN** Ctrl+C is pressed in `while (1) ++n;`
- **THEN** `dbx` prints the line, and `print n` shows the count

### Requirement: dbx can be left
`quit`, or the end of the input, MUST abandon the program and return to the shell. A line that `dbx` does not know MUST be named in a message.

#### Scenario: Quit at a stop
- **WHEN** `quit` is entered while a program is stopped
- **THEN** the shell prompts, and the next command runs as usual

### Requirement: Register variables are shown
The debugger MUST show the value of a `register` variable like that of any other variable in scope, both in the function that is stopped and in the functions that called it.

#### Scenario: In the function that is stopped
- **WHEN** the program stops where `register int i` is 3
- **THEN** `print i` gives `i = 3`

#### Scenario: In a caller
- **WHEN** the program stops in a function with a `register` variable of its own, called by one whose `register int i` is 3
- **THEN** an editor that asks for the variables of the caller gets 3 for `i`
