# snake-game Specification

## Purpose

TBD - created by archiving change add-c-snake. Update Purpose after archive.

## Requirements

### Requirement: Snake draws its field on the text page
`snake` MUST run from the OS shell as `/bin/snake.c` in text mode. It MUST clear the page, write `SCORE 0` from row 0, column 0, and draw `#` walls on rows 1 and 23 and columns 0 and 79. It MUST draw the snake as three cells facing right: the head `@` at column 40, row 12, and body `o` at columns 39 and 38.

#### Scenario: Opening screen
- **GIVEN** the root has `bin/snake.c` from `examples/bin/snake.c`
- **WHEN** I enter the shell command `snake`
- **THEN** text bank `$0400` is `$53` (`S`)
- **AND** text bank `$0450` is `$23` (top-left wall, row 1)
- **AND** text bank `$07E8` is `$40` (`@` at column 40, row 12)
- **AND** text bank `$07E7` is `$6F` (`o`)

### Requirement: Snake waits for the first key
The snake MUST NOT move until a key is latched. The game MUST show frames with `k_frame()` while it waits, and MUST seed `RNDSEED` from the number of frames that passed before the key. Then it MUST place the first food `*` on an empty cell inside the walls. A steering key that is not the reverse of the heading also sets the heading.

#### Scenario: No move before a key
- **GIVEN** snake is on its opening screen
- **WHEN** a first key is pressed
- **THEN** text bank `$07E8` is still `$40` (the key starts the game and does not move the snake)
- **AND** the food `*` is on the page

### Requirement: Steering
Left arrow `$08` or `a`, Right `$15` or `d`, Up `$10` or `w`, and Down `$0E` or `s` MUST set the heading for the next step. A key that reverses the last move MUST be ignored. Other keys, apart from quit, MUST be ignored.

#### Scenario: Reverse is ignored
- **GIVEN** snake is moving right
- **WHEN** I press Left
- **THEN** the head keeps moving right and the row does not change

#### Scenario: Turn up
- **GIVEN** snake is moving right with its head at column 40, row 12
- **WHEN** I press `w`
- **THEN** the head turns and the next step puts `@` one row up

### Requirement: One step per tick
Each tick MUST show the page with `k_frame()` right after the move and before it waits, then wait with `k_wait`, then latch a key with `k_frame()` and move the head one cell in the heading. The head's old cell becomes `o`. Unless the snake just ate, the tail cell MUST be blanked. The wait MUST start at 8 jiffies and drop by 1 for every 5 foods eaten, down to 3. A tick whose heading is up or down MUST wait twice as long, because a text cell is about twice as tall as it is wide.

#### Scenario: Step right
- **GIVEN** snake has started, moving right, with its head at column 40, row 12
- **WHEN** one tick passes
- **THEN** `@` is at column 41, row 12
- **AND** column 38, row 12 is blank

### Requirement: Eating grows the snake and scores
When the head enters the food cell, the score MUST rise by 1 and be redrawn on row 0. The snake MUST grow by one cell, because its tail stays for that step. New food MUST appear on a random empty cell inside the walls.

#### Scenario: Eat food
- **GIVEN** food is directly right of the head
- **WHEN** one tick passes
- **THEN** row 0 reads `SCORE 1`
- **AND** the snake is four cells long
- **AND** exactly one `*` is inside the walls

### Requirement: Collision ends the game
If the head moves into a wall or the snake's body, the game MUST stop moving and write `GAME OVER` on row 0 after the score. Then it MUST wait for a key: Return MUST start a new game from the opening screen with score 0, and Esc or `q` MUST quit.

#### Scenario: Hit the right wall
- **GIVEN** snake has started, moving right, with nothing in the way
- **WHEN** ticks pass until the head reaches column 79
- **THEN** row 0 shows `GAME OVER`
- **AND** the snake no longer moves

### Requirement: Quit returns to the shell
Esc `$1B` or `q`, pressed at any time, MUST clear the page, clear `KEYLAT`, leave text mode on, and return from `main` to the shell.

#### Scenario: Quit with q
- **GIVEN** snake is running
- **WHEN** I press `q`
- **THEN** the shell prompt is `/$ `
- **AND** memory `$0027` is `$00`

### Requirement: Food and crashes are heard
Eating MUST start a short note, and running into a wall or the body MUST start a burst of noise. Both MUST fade by themselves, without a pause in the game.

#### Scenario: Into the wall
- **WHEN** the snake runs into a wall
- **THEN** voice 1 plays noise and row 0 shows `GAME OVER`
