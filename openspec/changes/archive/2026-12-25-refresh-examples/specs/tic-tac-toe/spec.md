# Spec Delta

## ADDED Requirements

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
