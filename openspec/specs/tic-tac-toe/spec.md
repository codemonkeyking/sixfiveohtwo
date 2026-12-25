# tic-tac-toe Specification

## Purpose

Lets a 6502 program play human-versus-computer tic-tac-toe on the text page using kernal CHROUT, PLOT, CLS, RDKEY, and RND.

## Requirements

### Requirement: Computer opens in the center as O
`examples/ttt.asm` MUST load at `$0800`. The human mark MUST be `X` and the computer mark MUST be `O`. Before the first RDKEY, the computer MUST occupy cell 5 (center) with `O`.

#### Scenario: Opening mark
- **GIVEN** a computer
- **AND** tic-tac-toe is loaded at `$0800`
- **WHEN** the program runs until RDKEY pause
- **THEN** the center cell shows `O`
- **AND** the program is waiting at `$FD0C`

### Requirement: Digits 1-9 mark empty cells as X
Keys `$31`–`$39` MUST map to cells 1–9 in reading order. An empty cell MUST become `X`, then the computer MUST move if the game is not over. An occupied cell or any other key MUST leave the board unchanged and wait for another key.

#### Scenario: Human takes cell 1
- **GIVEN** the opening position with O in the center
- **WHEN** the host supplies key `$31`
- **THEN** cell 1 shows `X`
- **AND** cell 5 still shows `O`

#### Scenario: Occupied center is ignored
- **GIVEN** the opening position with O in the center
- **WHEN** the host supplies key `$35`
- **THEN** cell 5 still shows `O`
- **AND** the program is waiting at `$FD0C`

### Requirement: Computer prefers win, then block, then RND
If the computer can complete three `O`, it MUST take that cell. Else if the human would complete three `X` on the next move, the computer MUST take that blocking cell. Else it MUST JSR RND and occupy an empty cell from that byte, retrying while the chosen cell is filled.

#### Scenario: Computer blocks two X
- **GIVEN** a position where cells 1 and 2 are `X`, cell 5 is `O`, and cell 3 is empty
- **WHEN** it is the computer’s move
- **THEN** cell 3 shows `O`

### Requirement: Game over prints a result and returns
Three `X` in a line MUST print that X won, then RTS. Three `O` MUST print that O won, then RTS. Nine filled cells with no line MUST print a draw, then RTS.

#### Scenario: Draw ends the program
- **GIVEN** a play that fills all nine cells with no three in a line
- **WHEN** the last mark is placed
- **THEN** the page names a draw
- **AND** the program returns with RTS

### Requirement: Marks and results are heard
Each `X` and each `O` that is placed MUST start a note, one for each mark, and a key that places nothing MUST start none. The end of a game MUST start a chord of three voices, another for each result. No sound MUST delay the game.

#### Scenario: A move and its answer
- **WHEN** the human takes an empty cell and the computer answers
- **THEN** two notes have started

### Requirement: The score counts at once
When a game is won, the score at the top right MUST show it before the question whether to play again.

#### Scenario: O wins the first game
- **WHEN** the computer completes a line in the first game
- **THEN** the page shows `O WINS` and the score `X:00 O:01`
