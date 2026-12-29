# 196. Chess against the machine

Date: 2026-12-28

## Status

Accepted

## Context

The owner asked for chess for one person against the machine, with all rules, levels that take longer, and two boards, in hires and in text. The processor runs at 1.023 MHz, and `mcc` makes slow code. Published ideas help: Shannon's paper of 1950 for the value of a position, Knuth and Moore's of 1975 for alpha-beta pruning, Microchess and Video Chess for how little is enough. None of them was found to be in the public domain, so `NOTICE` names them, and code, tables and drawings are our own.

## Decision

- **The game is in `examples/lib/chess/game.h`**, with rules, record and opponent, and knows neither page nor keys. `chess.c` has both boards, and `chess_test.c` includes only the game. `chess -t` is the text board of the same program.
- **Moves and search are in assembly** ([ADR 0177](0177-assembly-and-interrupts-in-c-programs.md)). A square is row × 16 + column, so one `AND #$88` finds the edge, and the free half of each row holds the numbers of the pieces. What a ply needs is in arrays, not on the stack.
- **A move is made, and then the king is looked at.** Only the piece that moved, and one that slides over the square it left, can give check, so few squares have to be read.
- **The search goes one move deeper at a time until its time is over**, then follows captures for up to 8 plies. It leaves out a capture by a piece worth more that can be taken back, and one that cannot bring enough.
- **A level is a limit of time**: 2, 5, 15, 45, 120 and 300 seconds. A new depth is not begun after half of it. Rejected: a depth for each level, as the same depth takes many times longer in one position than in another.
- **Three times the same position, 50 moves, or too few pieces end the game without a claim.** So do 600 moves of each side, because the record has room for no more; that is a limit of this program, not a rule of chess.
- **Repetition is found by comparing whole positions**, kept in bank 1. Their values are compared first, which costs nothing. Rejected: a check sum alone, as a false draw would be an error in the rules.
- **Pieces are bytes in bank 1**, which the memory manager copies over a square of any color.

## Consequences

- The search sees 100 to 360 positions a second. How many plies the levels looked ahead, before captures, in six positions from the opening to the endgame:

| Level | Opening | Development | Many captures | Middle game | Rooks and pieces | Rook endgame |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 3 | 2 | 1 | 2 | 3 | 3 |
| 2 | 4 | 2 | 1 | 2 | 3 | 3 |
| 3 | 4 | 3 | 1 | 3 | 4 | 4 |
| 4 | 5 | 4 | 3 | 4 | 5 | 5 |
| 5 | 6 | 4 | 3 | 4 | 5 | 5 |
| 6 | 6 | 5 | 4 | 5 | 6 | 6 |

- A square is drawn in 7,100 cycles and the board in 467,000, half a second, so a move draws only what changed.
- The counts of moves for six known positions pin the rules, and a plain search in C pins the one in assembly.
- It has no opening book and knows no endgames by heart. It may fail to win with a king and a rook within 50 moves.
