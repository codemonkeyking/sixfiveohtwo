# Design

## Context

See proposal.md for why, and the spec for rules, keys and levels. What shapes the approach:

- The processor runs at 1.023 MHz. `mcc` makes slow code, and moving the search of `rails` to assembly made it eight times as fast ([ADR 0177](../../../../docs/adr/0177-assembly-and-interrupts-in-c-programs.md)). A file named by `#include "x.asm"` gets its arguments from the C stack, may use zero page `$D8`–`$FF`, reads globals as `GV_name`, and is always in main memory.
- A C program has `$0A00`–`$BAFF`, 45,312 bytes. The hardware stack has 256.
- `<text.h>` takes `$AE00`–`$DDFF` of bank 1. `$4000`–`$ADFF` is free for a program without `<pics.h>` and turned sprites. Hires page 1 is bank 2.
- Keys and the mouse reach a program only at `k_frame()`. The timer counts ticks without interrupts, as in `rails`.
- `text_panel` clears whole lines of the page, so it cannot be used beside a board.

Sources, for ideas only. None was found to be in the public domain, so no code, table or text is taken, and `NOTICE` names them:

- Claude Shannon, *Programming a Computer for Playing Chess*, Philosophical Magazine, 1950: the value of a position, and following captures to a quiet one.
- Donald Knuth and Ronald Moore, *An Analysis of Alpha-Beta Pruning*, Artificial Intelligence 6(4), 1975, pages 293–326, [doi:10.1016/0004-3702(75)90019-3](https://doi.org/10.1016/0004-3702(75)90019-3). This is the paper that the backlog looked for. No free copy was found.
- [Microchess](https://benlo.com/microchess/), Peter Jennings, 1976, and the [commented disassembly of Video Chess](https://nanochess.org/video_chess.html).
- Counts of moves: [Perft Results](https://www.chessprogramming.org/Perft_Results) of the Chess Programming Wiki, read on 2026-12-28.

## Goals / Non-Goals

**Goals:**
- Rules and search that tests call without a page, keys or time.
- One game with two views, so that neither has rules of its own.

**Non-Goals:**
- Strength for its own sake: no table of positions seen, no opening book, no tables of endgames.
- A library for boards or for searches. One program needs them.

## Decisions

- **One program, `chess`, and `-t` for text.** Both views are in it, chosen once at the start, behind the same few functions: show a square, show the lines at the side, ask for a move. Rejected: two programs, which would be built and tested twice.
- **A board of 16×8 bytes ("0x88").** A square is `row * 16 + column`, and a step left the board when `AND #$88` is not zero, which is the cheapest test on a 6502. The unused half of each row holds the number of the piece on each square, and a list has the square of each piece, so that generating moves does not look at 64 squares. Rejected: 8×8 with a border, which needs a table for the same test; bitboards, as 64 bits are eight bytes here.
- **Moves are made, then tested.** The generator lists moves without regard to one's own king; a move is made, and undone if the king is attacked. Undoing uses a record for each ply (what was captured, castling rights, en passant, count of 50, score). One routine, `attacked`, serves check, castling and mate.
- **Two assembly files**: `moves.asm` (generate, make, undo, attacked, count) and `search.asm` (value and search). C has the game in `game.h` (repetition, draws, the record, the levels' time), apart from `chess.c` (commands and both views), so that the tests take only the game. The person's moves are looked up in the generator's list, so both sides have the same rules.
- **Search: alpha-beta, one depth after the other**, until the time is over. The best move of the last depth is looked at first in the next. Captures come first, the most valuable victim by the least valuable piece. After the last whole move, a capture by a piece worth more that can be taken back is left out, and so is one that cannot bring the value up to what is there already. At the end of the depth, captures and promotions go on until the position is quiet, at most 8 plies more. Rejected: a fixed depth for each level, as the same depth takes many times longer in one position than in another.
- **What a ply needs is in arrays by ply**, not on the stack, which then has only return addresses. All moves lie in one list of 1,024; a ply that does not fit is valued as it is. Depth and quiet plies together end at 24.
- **The value of a position is kept up by each move**: pieces, and a table for each kind that says how good a square is, with numbers of our own. The king has a second table when few pieces are left. In 16 bits, with a pawn as 100. Mates are above all other values and lose 1 for each ply, so the shortest is best. Rejected for now: counting the moves of each side, which would generate at every end of the search.
- **Time decides the levels.** The search looks at the timer at each position and calls `k_frame()` every 8 ticks for Space and `q`. When the time is over it undoes its moves and returns the best of the last whole depth, or of this one if its first move was finished. The first legal move is known before anything else. So a limit holds at any speed of the search, and the measurement only tells how deep each level sees. **The times in the spec are chosen before that measurement**: task 3.5 measures, and changes them in the spec if a level sees no deeper than the one below it.
- **Repetition is found exactly, in C.** Each position since the last capture or pawn move is kept in 34 bytes (64 nibbles, and side, castling and en passant) in bank 1 at `$5B00`, at most 101 of them. En passant counts only when such a capture is legal. The values of the positions are compared first, as equal ones have equal values. Rejected: a check sum alone, as two positions with the same one would be a false draw. The search does not see repetitions, but a move of its first ply that leads to a position that was there has the value of a draw.
- **The game is a list of moves.** Each has what is needed to undo it, 8 bytes in bank 1 from `$6C00`, so taking back undoes moves. If the last one was a capture or a pawn move, the game goes back to the one before that and forward again, which restores the kept positions. The list has 600 moves of each side; a game that fills it ends as a draw. The rule of 50 moves allows longer games, but nobody plays one here.
- **Draws need no claim.** The rules let a player claim after three times or 50 moves. A dialog for it would add nothing against a machine. ADR 0196 says so.
- **Chance only at the first ply** of the first four moves of the machine: each move gets 0 to 15 hundredths of a pawn more. Tests set the seed, or turn it off.
- **Pieces: one drawing for each of six kinds**, 24×24 in a header, as text with see-through, edge, body and light. They are loaded twice, in the colors of the sides: 12 × 576 = 6,912 bytes of bank 1 at `$4000`–`$5AFF`. `mm_rectkey` draws one over a square of any color. The edge of both sides differs from both colors of squares. The drawings are our own.
- **The page**: the board at the left, 192×192, its letters in the 8 rows below and its digits in the 8 columns to the right, with `text_small`. The remaining 120 columns have 15 characters, enough for `12. e2e4 e7e5`. Text goes on paper with `text_put`, padded with blanks.
- **The text board** has squares of 4 columns and 2 rows, which look square. It is 32×16 with the panel to the right and the line to type in below.
- **No segments at first.** The program should fit in main memory. If it does not, the drawings and their loading are the first to go into a `#pragma paged` part, as they are used once.

## Risks / Trade-offs

- [The search may see only two or three plies] → capture sequences are followed, so that it does not lose pieces to simple exchanges. The measurement comes before the views, and the ADR records the depths.
- [It may not mate with king and rook, as that takes more moves than it sees] → the king's second table drives a king to the edge. A won endgame that ends after 50 moves is accepted.
- [A quiet search can take long in wild positions] → it looks at the time as well, and at most 8 plies.
- [An error in making or undoing moves shows up far from its cause] → counts of six known positions, and after each count the board, lists and value must be the same as before.
- [Counting to depth 3 may make the suites slow] → those of up to 10,000 are in `chess_test.c`; the longer ones run once from Rust.
- [Tests of the choice of a move break when values change] → they use only positions with one right answer: a mate, or a piece for nothing.
- [Ideas from sources with unclear licenses] → no code or tables are copied, also none of the well-known tables for squares.
