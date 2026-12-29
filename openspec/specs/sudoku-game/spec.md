# sudoku-game Specification

## Purpose

Sudoku for one person, an example in C: it makes puzzles of three grades, helps to solve them by hand with notes and hints, and solves them with the steps that a person would use.

## Requirements

### Requirement: Start
`sudoku` MUST ask for a grade and then show a new puzzle of it on the hires page. `sudoku file` MUST show the puzzle in that file. More arguments, or one that begins with `-`, MUST print how to use the program and end with status 1.

#### Scenario: A new puzzle
- **WHEN** I enter the shell command `sudoku` and press `1`
- **THEN** the page shows a board of 9×9 cells with an easy puzzle

#### Scenario: A wrong argument
- **WHEN** I enter the shell command `sudoku -x`
- **THEN** a line with `-x` and the usage is printed
- **AND** the status is 1

### Requirement: Puzzles from a file
A puzzle file MUST have 81 cells in rows from the top left: a digit from 1 to 9, or `.` or `0` for an empty cell. Blanks and line ends MUST be ignored. A file that cannot be read, has another character or another number of cells MUST be refused with a message that names the file and what is wrong, and status 1.

#### Scenario: Nine lines
- **WHEN** the file has nine lines of nine cells
- **THEN** the board shows its digits as given, and the grade of the puzzle

#### Scenario: Too short
- **WHEN** the file has 80 cells
- **THEN** the message has the name of the file and `80`

#### Scenario: Another character
- **WHEN** the file has an `x`
- **THEN** the message has the name of the file and `x`

### Requirement: One solution
Every puzzle that is shown MUST have exactly one solution. A file whose puzzle has none or more than one MUST be refused with a message that says which, and status 1. One with fewer than 17 digits, which never has only one, MUST be refused with a message that says so.

#### Scenario: Two solutions
- **GIVEN** a file with a puzzle that can be completed in two ways
- **WHEN** I start `sudoku` with it
- **THEN** the message says that it has more than one solution

#### Scenario: No solution
- **GIVEN** a file with 17 digits or more, and the same digit twice in a row
- **WHEN** I start `sudoku` with it
- **THEN** the message says that it has no solution

#### Scenario: Too few digits
- **GIVEN** a file with 16 digits, none twice in a row, column or box
- **WHEN** I start `sudoku` with it
- **THEN** the message says that it has fewer than 17 digits

### Requirement: Steps of the solver
The solver MUST know these steps and use the first that helps, in this order: a single candidate; the only place for a digit in a box, row or column; pointing pairs, where the places of a digit in a box lie in one line or those in a line lie in one box; pairs, naked or hidden; triples, naked or hidden; and X-wings in rows or columns.

#### Scenario: One puzzle for each step
- **GIVEN** a position where one of these steps helps and none before it does
- **WHEN** the solver looks for a step
- **THEN** it finds that step, with its cells, its digits and what it rules out

#### Scenario: Never a wrong step
- **WHEN** the solver solves a puzzle with one solution
- **THEN** no step sets a digit that is not in the solution, or rules out one that is

### Requirement: Guess only as the last resort
The solver MUST guess only when no step helps, and MUST go back when a guess leads to a contradiction. It MUST solve every puzzle with one solution.

#### Scenario: Beyond the steps
- **GIVEN** a puzzle where no step helps before it is complete
- **WHEN** the solver solves it
- **THEN** it finds the solution and reports that it guessed

#### Scenario: Steps are enough
- **GIVEN** a puzzle that the steps complete
- **WHEN** the solver solves it
- **THEN** it reports no guess

### Requirement: Grades
The grade MUST be that of the hardest step the solver needs: easy for single candidates and only places, medium for pointing pairs and pairs, and hard for triples and X-wings. A puzzle from a file that needs a guess MUST be shown with the grade `GUESS`.

#### Scenario: Few digits but easy
- **GIVEN** a puzzle with 24 digits that single candidates and only places complete
- **WHEN** it is graded
- **THEN** it is easy

#### Scenario: A pair is needed
- **GIVEN** a puzzle that needs a pair and nothing harder
- **WHEN** it is graded
- **THEN** it is medium

### Requirement: Puzzles that are made
A made puzzle MUST have the grade that was chosen, and so MUST never need a guess. An easy one MUST have at least 36 digits given. Two puzzles made one after the other MUST differ.

#### Scenario: Each grade
- **WHEN** puzzles are made for each grade
- **THEN** the solver gives each the grade that was asked for

### Requirement: Waiting for a puzzle
A puzzle MUST be on the page within 60 seconds of choosing its grade at 1.023 MHz. Meanwhile the page MUST show that the machine is at work, and Esc MUST go back to the choice of the grade.

#### Scenario: Bad luck
- **GIVEN** no puzzle of the grade was found in time
- **WHEN** the time is over
- **THEN** the page still shows a puzzle of that grade

#### Scenario: Esc
- **WHEN** I press Esc while a puzzle is made
- **THEN** the page asks for a grade again

### Requirement: Set digits
The arrows or a click MUST choose a cell, and a digit key MUST write that digit in it. `0`, `.` or Delete MUST empty it. A digit that was given MUST NOT change, and MUST look different from one that was entered.

#### Scenario: Enter and empty
- **WHEN** I choose an empty cell and press `5`, then `0`
- **THEN** the cell shows a 5, and then is empty

#### Scenario: A given digit
- **WHEN** I press `5` in a cell whose digit was given
- **THEN** the cell is as before

### Requirement: Candidates by hand
`P` MUST switch between digits and candidates, and the page MUST show which is on. With candidates on, a digit key in a cell without a digit MUST add that small digit, or remove it if it is there. Each MUST have its own place in the cell.

#### Scenario: Two candidates
- **WHEN** I press `P`, `3` and `7` in an empty cell
- **THEN** the cell shows a small 3 and a small 7

#### Scenario: Once more
- **WHEN** I press `3` again
- **THEN** only the small 7 is left

### Requirement: Fill in candidates
`A` MUST write in each empty cell the digits that its row, column and box do not have, except those that a hint has ruled out.

#### Scenario: All cells
- **WHEN** I press `A`
- **THEN** each empty cell shows its candidates

### Requirement: Candidates follow digits
When a digit is entered, it MUST disappear from the candidates of the cells in the same row, column and box. Taking the entry back MUST restore them.

#### Scenario: Enter, then undo
- **GIVEN** two empty cells of a row show a small 4
- **WHEN** I enter 4 in one, and press `U`
- **THEN** the small 4 of the other disappears, and is there again

### Requirement: Highlight a digit
`F` and a digit MUST highlight all cells that have that digit or show it as a candidate. `F` and `0` MUST end it.

#### Scenario: Sevens
- **WHEN** I press `F` and `7`
- **THEN** each cell with a 7 and each small 7 is highlighted

### Requirement: Wrong entries
The same digit twice in a row, column or box MUST be marked at once. `C` MUST mark every entry that is not that of the solution, until the entry changes. Nothing else MUST tell that such an entry is wrong, except a hint.

#### Scenario: Twice in a row
- **WHEN** I enter a digit that its row already has
- **THEN** both are marked

#### Scenario: Wrong, but not yet seen
- **GIVEN** an entry that is not in the solution and breaks no rule yet
- **WHEN** I press `C`
- **THEN** it is marked, and was not before

### Requirement: Undo
`U` MUST take back the last change of digits or candidates, at least the last 40 of them. With nothing to take back it MUST do nothing.

#### Scenario: Filled in by mistake
- **GIVEN** candidates that I set by hand
- **WHEN** I press `A` and then `U`
- **THEN** only my candidates are there

### Requirement: Hints
`H` MUST name the solver's next step, mark its cells and say why it holds. If the step sets a digit, that digit MUST NOT be told yet. `H` once more MUST carry the step out: set the digit, or remove the candidates that are ruled out. Any other command MUST drop the hint.

#### Scenario: A digit
- **GIVEN** a row where one digit has only one place left
- **WHEN** I press `H`
- **THEN** the page names the step and marks the row, and does not say which digit it is
- **WHEN** I press `H` again
- **THEN** the digit is in its cell

#### Scenario: Something ruled out
- **GIVEN** the next step is a pair
- **WHEN** I press `H` twice
- **THEN** the pair's digits are gone from the candidates of the other cells
- **AND** the next hint is another step

### Requirement: Hints and one's own notes
A hint MUST NOT name a step that only rules out what the person's candidates no longer show. It MUST NOT rely on the person's candidates otherwise, as they may be wrong.

#### Scenario: Already seen
- **GIVEN** I removed from my candidates what the next pair rules out
- **WHEN** I press `H`
- **THEN** the hint is the step after it

#### Scenario: A wrong note
- **GIVEN** I removed the right digit from the candidates of a cell
- **WHEN** I press `H` until the puzzle is solved
- **THEN** every digit is that of the solution

### Requirement: A hint after an error
When an entry is not that of the solution, `H` MUST say so instead of naming a step, and `H` once more MUST mark it.

#### Scenario: A wrong digit
- **GIVEN** one entry is wrong
- **WHEN** I press `H` twice
- **THEN** the page says that an entry is wrong, and then marks it

### Requirement: A hint without a step
When no step helps, `H` MUST say that only a guess is left, and `H` once more MUST set the right digit in one cell.

#### Scenario: From a file
- **GIVEN** a puzzle with the grade `GUESS` where no step helps
- **WHEN** I press `H` twice
- **THEN** the page says so, and then one more cell has its digit

### Requirement: The machine solves
`S` MUST let the solver go on from the entries that are right, one step a second, with the name of each step. Any key MUST stop it, and what it did MUST stay. Wrong entries MUST be removed first.

#### Scenario: To the end
- **WHEN** I press `S` and wait
- **THEN** the board is filled with the solution

#### Scenario: Stop
- **WHEN** I press Space after some steps
- **THEN** the steps stay, and I can go on by hand

### Requirement: End
When every cell has the digit of the solution, the page MUST show `SOLVED`. `N` MUST ask for a grade and begin a new puzzle. `Q` or Esc on the board or at the choice of the grade MUST end the program with status 0 and give the shell its page and colors back.

#### Scenario: The last digit
- **GIVEN** one cell is empty
- **WHEN** I enter its digit
- **THEN** the page shows `SOLVED`

#### Scenario: Quit
- **WHEN** I press `Q`
- **THEN** the shell shows its prompt in its own colors
