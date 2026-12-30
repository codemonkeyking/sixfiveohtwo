# falling-blocks-game Specification

## Purpose

A game of falling blocks on the text page, an example in C of an action game with levels and a list of best scores in a file.

## Requirements

### Requirement: Opening screen
`quarry` MUST run from the OS shell as `/bin/quarry.c` in text mode. It MUST clear the page and show its name, an empty pit, score 0, level 1, rows 0, the keys and the best scores. No stone MUST fall until a key is pressed. Esc or `q` MUST quit, and any other key MUST only start the game.

#### Scenario: Before the first key
- **WHEN** I enter the shell command `quarry`
- **THEN** the page shows `QUARRY`, `SCORE 0`, `LEVEL 1` and `ROWS 0`
- **AND** the pit is empty

#### Scenario: The first key starts
- **GIVEN** the opening screen
- **WHEN** I press Left
- **THEN** a stone is at the top of the pit, in its middle
- **AND** another one is shown as the next

### Requirement: The pit
The pit MUST be 12 blocks wide and 20 deep, with walls at both sides and a floor. Each block MUST take two columns and one row of the text page.

#### Scenario: Its place on the page
- **WHEN** the opening screen is shown
- **THEN** the pit covers columns 28 to 51 of rows 2 to 21
- **AND** the walls are in columns 26, 27, 52 and 53, and the floor in row 22

### Requirement: Seven kinds of stones
A stone MUST be one of the seven shapes that four blocks joined at their sides can have when they may be turned but not flipped. Each kind MUST have a pair of characters and a color of its own, so that kinds can be told apart without color.

#### Scenario: Kinds differ
- **WHEN** each of the seven kinds is drawn
- **THEN** each shows four blocks
- **AND** no two kinds have the same characters

### Requirement: The next stone
The stone shown as the next MUST be the one that falls next. Kinds MUST be chosen at random, from a seed that depends on when the first key came.

#### Scenario: Next becomes current
- **GIVEN** a game that shows a kind as the next
- **WHEN** the falling stone lands
- **THEN** a stone of that kind appears at the top
- **AND** a next one is shown

### Requirement: Moving a stone
Left arrow or `a` and Right arrow or `d` MUST move the stone one block to that side. Down arrow or `s` MUST lower it by one row. A move into a wall or another stone MUST change nothing. Keys without a meaning MUST be ignored.

#### Scenario: One to the left
- **WHEN** I press `a` while there is room
- **THEN** the stone is one block, two columns, further left

#### Scenario: At the wall
- **GIVEN** a stone at the left wall
- **WHEN** I press Left
- **THEN** it stays where it is

### Requirement: Turning a stone
Up arrow or `w` MUST turn the stone clockwise by a quarter. If it does not fit there, the game MUST try it one block to the left, one to the right, two to the left and two to the right, and take the first place that fits. If none does, the stone MUST stay as it was.

#### Scenario: Four turns
- **WHEN** a stone with room around it is turned four times
- **THEN** it is as it was before

#### Scenario: Beside a wall
- **GIVEN** the long stone upright at the right wall, with room to its left
- **WHEN** I press Up
- **THEN** it lies flat inside the pit

#### Scenario: No room
- **GIVEN** the long stone upright in a gap one block wide and deeper than the stone
- **WHEN** I press Up
- **THEN** it stays upright

### Requirement: Falling and landing
A stone MUST fall by one row at each interval of its level. When it cannot go down at the end of an interval, or when Down is pressed there, it MUST land: it stays in place and the next stone appears. Until then it MUST still be possible to move and turn it.

#### Scenario: Falls by itself
- **GIVEN** a game at level 1 without a key pressed
- **WHEN** 30 jiffies of waiting pass
- **THEN** the stone is one row lower

#### Scenario: Slides under an edge
- **GIVEN** a stone that rests on the floor beside a gap, before its interval ends
- **WHEN** I press the key towards the gap
- **THEN** it moves into the gap

### Requirement: Dropping a stone
Space MUST move the stone down as far as it can go and land it at once. Each row it passes MUST give one point.

#### Scenario: Into the empty pit
- **GIVEN** a stone at the top of an empty pit
- **WHEN** I press Space
- **THEN** it lies on the floor and the next stone appears
- **AND** the score is the number of rows it passed

### Requirement: Full rows go away
When a stone lands, every row without a gap MUST be marked for a moment and then go away, and what is above MUST move down by as many rows. Rows with a gap MUST keep their shape.

#### Scenario: Two rows with one between
- **GIVEN** a landing that fills two rows, with an unfilled row between them
- **WHEN** they have gone
- **THEN** the row between is kept and lies one row lower
- **AND** the count of rows is higher by 2

### Requirement: Score
One, two, three or four rows with one stone MUST give 10, 30, 60 or 100 points, times the level at which the stone landed. The score MUST stop at 65535 and MUST NOT start again from 0.

#### Scenario: Three rows at level 2
- **GIVEN** level 2
- **WHEN** a stone fills three rows
- **THEN** the score rises by 120 in addition to the points of a drop

#### Scenario: The highest score
- **GIVEN** a score of 65500
- **WHEN** 100 points are added
- **THEN** the score is 65535

### Requirement: Levels
The level MUST start at 1 and rise by one for every 10 rows, up to 10. The interval of a fall MUST be 30 jiffies of waiting at level 1 and 3 fewer for each further level, so 3 at level 10.

#### Scenario: Ten rows
- **GIVEN** level 1 with 9 rows
- **WHEN** a stone fills two rows
- **THEN** the page shows `LEVEL 2` and `ROWS 11`
- **AND** a stone falls every 27 jiffies

### Requirement: Pause
`p` MUST stop the fall and hide the stones in the pit, and show `PAUSED`. The next key MUST bring back the same position and MUST do nothing else, except that Esc and `q` quit.

#### Scenario: Nothing moves
- **GIVEN** a paused game
- **WHEN** time passes and I press Space
- **THEN** the stone is where it was before the pause

### Requirement: End of a game
When a new stone does not fit at the top, the game MUST end and show `GAME OVER`. After the best scores were shown, Return MUST lead to a new game from the opening screen, and Esc or `q` MUST quit.

#### Scenario: The pit is full
- **WHEN** stones are dropped in the middle until one no longer fits
- **THEN** the page shows `GAME OVER`
- **AND** Return leads to an empty pit with `SCORE 0`

### Requirement: Best scores
The best eight scores above 0 MUST be kept in `/lib/quarry.best`, highest first, an earlier one before a later one that is equal. Each MUST have a name, the score and the level. When a game ends with a score that belongs there, the game MUST ask for a name of up to 8 characters: Return accepts it, or `nobody` when it is empty, Backspace corrects it, and Esc leaves the score out.

#### Scenario: A name for a score
- **GIVEN** no best scores
- **WHEN** a game ends with 240 points and I type `ada` and Return
- **THEN** the list shows `ada` with 240 in its first place
- **AND** the list is the same after `quarry` is started again

#### Scenario: Return without a name
- **WHEN** the game asks for a name and I press Return
- **THEN** the list shows the score with `nobody`

#### Scenario: Not good enough
- **GIVEN** eight best scores of 500 or more
- **WHEN** a game ends with 240 points
- **THEN** no name is asked for and the file is unchanged

### Requirement: Files that fail
A file of best scores that is missing, or is not one that this game wrote, MUST count as an empty list. When the file cannot be written, the game MUST show the list with `NOT SAVED` and go on.

#### Scenario: A damaged file
- **GIVEN** `/lib/quarry.best` has other content
- **WHEN** `quarry` starts
- **THEN** the opening screen shows no best scores

#### Scenario: A read-only root
- **GIVEN** the file cannot be written
- **WHEN** a name was given for a score
- **THEN** the page shows the list and `NOT SAVED`
- **AND** Return starts a new game

### Requirement: Sounds
A landing, full rows, a new level and the end of a game MUST each have a sound of their own, which fades by itself and does not delay the game.

#### Scenario: A stone lands
- **WHEN** a stone is dropped
- **THEN** voice 1 plays, and the next stone falls meanwhile

### Requirement: Quit returns to the shell
Esc or `q` during a game MUST end it without an entry in the best scores, clear the page, clear the key latch, and return to the shell in text mode.

#### Scenario: Quit with q
- **GIVEN** a stone is falling
- **WHEN** I press `q`
- **THEN** the shell prompt is `/$ `
- **AND** memory `$0027` is `$00`
