# chess-game Specification

## Purpose

Chess for one person against the machine, an example in C with its search in assembly, played on a hires board or on the text page.

## Requirements

### Requirement: Two boards
`chess` MUST show the game in hires, and `chess -t` on the text page. Rules, opponent, levels and commands MUST be the same in both. Any other argument MUST print how to use the program and end with status 1.

#### Scenario: Hires
- **WHEN** I enter the shell command `chess`
- **THEN** the hires page shows a board with 32 pieces

#### Scenario: Text
- **WHEN** I enter the shell command `chess -t`
- **THEN** the text page shows a board with 32 pieces

#### Scenario: A wrong argument
- **WHEN** I enter the shell command `chess -x`
- **THEN** a line with `-x` and the usage is printed
- **AND** the status is 1

### Requirement: Legal moves
The program MUST accept every move that the rules of chess allow and no other, for the person and for the machine. A move that leaves one's own king attacked MUST be refused.

#### Scenario: Counted from the start
- **WHEN** all sequences of three moves from the initial position are counted
- **THEN** there are 8,902

#### Scenario: Counted where many rules meet
- **GIVEN** the position `r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -`
- **WHEN** all sequences of three moves are counted
- **THEN** there are 97,862

#### Scenario: A pinned piece
- **GIVEN** a knight that stands between its king and a rook of the other side
- **WHEN** I move the knight
- **THEN** the move is refused and the position is as before

### Requirement: Castling
Castling MUST be entered as the move of the king by two squares, and MUST move the rook too. It MUST be refused when the king or that rook has moved, when a piece is between them, or when the king is attacked, passes an attacked square or lands on one.

#### Scenario: On the short side
- **GIVEN** White may castle and f1 and g1 are empty
- **WHEN** I play `e1g1`
- **THEN** the king is on g1 and the rook on f1

#### Scenario: Through an attack
- **GIVEN** a black rook attacks f1
- **WHEN** I play `e1g1`
- **THEN** the move is refused

### Requirement: En passant
A pawn that moved two squares MUST be open to capture by a pawn beside it as if it had moved one, in the next move only.

#### Scenario: At once
- **GIVEN** a white pawn on e5, and Black has just played `d7d5`
- **WHEN** I play `e5d6`
- **THEN** the white pawn is on d6 and d5 is empty

#### Scenario: Too late
- **GIVEN** the same position, but each side has made another move since
- **WHEN** I play `e5d6`
- **THEN** the move is refused

### Requirement: Promotion
A pawn that reaches the last row MUST become a queen, rook, bishop or knight, as the player chooses. The machine MUST consider all four.

#### Scenario: A knight
- **GIVEN** a white pawn on e7, and e8 is empty
- **WHEN** I play e7 to e8 and choose the knight
- **THEN** a white knight is on e8

### Requirement: Checkmate and stalemate
When the side to move has no legal move, the game MUST end: as a win for the other side if the king is attacked, and as a draw if not. A check that does not end the game MUST be shown.

#### Scenario: Mate
- **WHEN** a move attacks the king and no move is left
- **THEN** the page shows `CHECKMATE` and who won

#### Scenario: Stalemate
- **WHEN** the side to move is not in check and has no move
- **THEN** the page shows `DRAW` and `STALEMATE`

### Requirement: Other draws
The game MUST end as a draw, without a claim, when a position occurs for the third time, when 50 moves of each side had no capture and no pawn move, or when only the kings are left with at most one bishop or knight. Positions are the same when the same side is to move with the same pieces, castling rights and en passant capture. Checkmate MUST come before the 50 moves.

#### Scenario: Three times
- **WHEN** both sides move a knight out and back twice from the initial position
- **THEN** the page shows `DRAW` and `REPETITION`

#### Scenario: Castling was lost between
- **GIVEN** a position that occurred twice, the first time with a right to castle that is now lost
- **WHEN** it occurs again
- **THEN** the game goes on

#### Scenario: Fifty moves
- **WHEN** the hundredth move in a row without a capture or pawn move is made and is not mate
- **THEN** the page shows `DRAW` and `50 MOVES`

### Requirement: The longest game
A game MUST end as a draw when each side has made 600 moves.

#### Scenario: Move 600
- **WHEN** Black makes move 600 and the game is not over by another rule
- **THEN** the page shows `DRAW` and `600 MOVES`

### Requirement: The opponent
The machine MUST answer each move of the person with a legal move. It MUST prefer the shortest mate it has found, and MUST NOT choose a move that repeats a position while it sees itself ahead with another.

#### Scenario: Mate in one
- **GIVEN** a position in which the machine can mate at once
- **WHEN** it moves at any level
- **THEN** it is mate

#### Scenario: A piece for nothing
- **GIVEN** a queen of the person that can be captured without loss, and no mate
- **WHEN** the machine moves at any level
- **THEN** it captures the queen

### Requirement: Levels
There MUST be levels 1 to 6, with at most 2, 5, 15, 45, 120 and 300 seconds of the machine's clock for a move. A new game MUST begin at the level of the last one, and the first at level 2. The machine MUST move sooner when it has only one legal move or has found a mate.

#### Scenario: In time
- **GIVEN** level 3
- **WHEN** the machine thinks about a position with many moves
- **THEN** its move is on the board after at most 16 seconds

#### Scenario: One move
- **GIVEN** level 6, and a position in which the machine has one legal move
- **WHEN** it is to move
- **THEN** it moves within a second

### Requirement: Move now
While the machine thinks, Space MUST make it play the best move found so far, and `q` MUST quit. Both MUST act within half a second. Other keys MUST be ignored.

#### Scenario: Impatient
- **GIVEN** the machine has been thinking for 10 seconds at level 6
- **WHEN** I press Space
- **THEN** a legal move of the machine is on the board within half a second

### Requirement: Games differ
In the first four moves of the machine it MUST choose by chance among moves that it values nearly the same. The seed MUST depend on when the person's first key came.

#### Scenario: Two games
- **GIVEN** games that began with different seeds
- **WHEN** I open each with `e2e4`
- **THEN** not all answers of the machine are the same

### Requirement: Commands
`n` MUST start a new game, `s` MUST change sides, `u` MUST take back the last move of the person and the answer to it, `l` with a digit from 1 to 6 MUST set the level, and `q` MUST quit to the shell. A new game MUST need a confirmation while one is going on. The page MUST show these keys.

#### Scenario: Take back
- **GIVEN** I played `e2e4` and the machine answered
- **WHEN** I give the command `u`
- **THEN** the board shows the initial position and it is my move

#### Scenario: Take back after the end
- **GIVEN** a game that ended with checkmate
- **WHEN** I give the command `u`
- **THEN** the game goes on from before my last move

#### Scenario: Nothing to take back
- **GIVEN** the initial position
- **WHEN** I give the command `u`
- **THEN** nothing changes

### Requirement: Sides
The person MUST begin the first game as White. After `s` the machine MUST play the side that the person had, and move at once if it is its turn. The board MUST show the person's side at the bottom.

#### Scenario: Black
- **GIVEN** the initial position
- **WHEN** I give the command `s`
- **THEN** a1 is at the top right
- **AND** the machine makes the first move

### Requirement: What the page shows
Beside the board the page MUST show the last moves of both sides with their numbers, the level, whose turn it is, and the time that each side has used. The time of the side to move MUST go on while the person or the machine thinks. The squares of the last move MUST be marked.

#### Scenario: After two moves
- **GIVEN** I played `e2e4` and the machine answered `e7e5`
- **WHEN** it is my turn
- **THEN** the page shows `1. e2e4 e7e5`
- **AND** e7 and e5 are marked

### Requirement: The text board
Each square MUST have the color of a light or dark square and each piece a letter of `KQRBNP`, capital for White and small for Black, so that they can be told apart without color. Rows and columns MUST have their digits and letters.

#### Scenario: The initial position
- **WHEN** the text board is shown
- **THEN** the row of 1 shows `R N B Q K B N R` and the row of 8 `r n b q k b n r`, with blanks between

### Requirement: Typed moves
On the text board a line that ends with Return MUST be a move or a command. A move is two squares, with `q`, `r`, `b` or `n` after them for a promotion, and a queen without. Backspace MUST take back a character. A line that is neither, or a move that is not legal, MUST be told with the line itself, and change nothing.

#### Scenario: A move
- **WHEN** I type `e2e4` and Return
- **THEN** the white pawn is on e4

#### Scenario: Not legal
- **WHEN** I type `e2e5` and Return in the initial position
- **THEN** the page shows a message with `e2e5`
- **AND** it is still my move

### Requirement: The hires board
The board MUST have squares of 24 by 24 pixels, with a picture for each kind of piece, and the colors of the two sides MUST differ on light and on dark squares. A move MUST redraw only the squares that changed.

#### Scenario: Two kings
- **WHEN** the initial position is shown
- **THEN** e1 and e8 show the same picture in two colors
- **AND** both can be told from their squares

### Requirement: Choosing squares
On the hires board the arrows MUST move a cursor and Return MUST choose its square; a click with the left button MUST choose the square below it. Choosing a piece of one's own MUST mark it and where it can go. Then choosing one of these squares MUST make the move, and any other MUST drop the choice, or take another piece of one's own. A promotion MUST ask for the piece.

#### Scenario: With the keys
- **GIVEN** the cursor is on e2 in the initial position
- **WHEN** I press Return
- **THEN** e2, e3 and e4 are marked
- **AND** after Up, Up and Return the pawn is on e4

#### Scenario: With the mouse
- **WHEN** I click on e2 and then on e4 in the initial position
- **THEN** the pawn is on e4

#### Scenario: Not a target
- **GIVEN** e2 is chosen
- **WHEN** I choose e6
- **THEN** no square is marked as chosen and it is still my move

### Requirement: Leaving
After `q` the shell's prompt MUST be on the text page with the colors that it had before the program.

#### Scenario: Back to the shell
- **GIVEN** a game on the hires board
- **WHEN** I press `q`
- **THEN** the text page is shown with a prompt
- **AND** its 16 colors are as before
