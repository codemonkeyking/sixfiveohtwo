# Spec Delta

## ADDED Requirements

### Requirement: A saved game
A person MUST be able to save the game in the middle of a turn, and `rails` without arguments MUST then offer to go on with it: with the same map, money, contracts and rest of the turn. When the file cannot be written, the game MUST say so and go on. A file that is cut off or of something else MUST lead to a new game. The end of the game MUST remove its file.

#### Scenario: The next evening
- **GIVEN** a game that was saved in the second turn
- **WHEN** the person enters `rails` and presses `y`
- **THEN** the picture is as it was when the game was saved

### Requirement: Best results
After a game with persons, the four best results of persons so far MUST be shown and kept, with the worth, the railroad, the turn and the date.

#### Scenario: Better than the second
- **GIVEN** four results are kept
- **WHEN** a person ends with more than the second of them
- **THEN** the new one is second, and the last one is gone

## MODIFIED Requirements

### Requirement: The end
The game MUST end after the round in which a railroad joins four of the seven big cities and is worth 250 or more in money, shares and half its engine, or after 60 turns. The one that is worth most MUST win. In a person's turn `q` MUST offer to leave, with or without saving. In a game of computers only, it MUST end the game.

#### Scenario: Computers finish
- **WHEN** four computers play at two different times
- **THEN** both games end, and they differ
