# Tasks

Each test comes before its code and is seen to fail first. `T` is `make tdd T=test/chess_test.c`, and `R` is `cargo test -p six-examples chess`.

## 1. A still board in hires

- [x] 1.1 `crates/examples/tests/all/chess.rs`: the initial position has 32 pieces in the right squares, kings look alike but for their colors, and both sides differ from light and dark squares; then `examples/lib/chess/pieces.h` and a `chess.c` that only draws. `R` passes
- [x] 1.2 Look at a `six -headless -screenshot` picture: all six kinds can be told apart, on both colors of squares and also in gray, and 15 characters fit beside the board. Measure the cycles to draw one square and the board, and write them down for the ADR

## 2. Rules

- [x] 2.1 `examples/test/chess_test.c` with a reader for positions (FEN), used by the tests only; then the board and the lists of pieces. `T` passes
- [x] 2.2 `moves.asm`: `attacked` by each kind, with pieces between and at the edges. `T` passes
- [x] 2.3 Generate, make and undo: single tests for castling, en passant and promotion as in the spec, and that undoing restores everything. `T` passes
- [x] 2.4 Counts (perft): initial position 20, 400, 8,902; position 2 (Kiwipete) 48, 2,039; position 3 14, 191, 2,812; position 4 6, 264, 9,467; position 5 44, 1,486; position 6 46, 2,079. FENs are on the page that design.md names. `T` passes
- [x] 2.5 The longer counts from Rust: position 2 97,862, position 5 62,379 and position 6 89,890 at depth 3. `R` passes, and its time is written down
- [x] 2.6 The end of a game in C: checkmate, stalemate, repetition with lost castling and with en passant, 50 moves with and without mate, too few pieces, move 600. `T` passes
- [x] 2.7 The list of moves and taking back, also after the end and with nothing to take back. `T` passes

## 3. The opponent

- [x] 3.1 The value of a position: the same for both sides when mirrored, and after making and undoing moves the same as when worked out anew. `T` passes
- [x] 3.2 `search.asm` with a fixed depth: mate in one and in two, a queen for nothing, no capture that loses a piece, stalemate avoided when ahead. `T` passes
- [x] 3.3 The same values as a plain search without pruning, written in C in the test, for a few positions at depth 2. `T` passes
- [x] 3.4 Depth after depth with a limit of time, one legal move, a found mate, Space and `q`; the board is as before when it stops at any point. `T` and `R` pass
- [x] 3.5 Measure positions a second and the depth that each level reaches in six positions, from opening to endgame. Change the times in the spec if a level sees no deeper than the one below it, and write the numbers down for the ADR
- [x] 3.6 Chance in the first four moves, and the value of a draw for a move that repeats a position. `T` passes

## 4. The text board

- [x] 4.1 `features/chess.feature`: `chess -t` shows the board, digits, letters and keys, and `chess -x` the usage; then the view. `make bdd` passes
- [x] 4.2 Scenarios for typed moves, wrong lines, Backspace, promotion and the answer of the machine; then the line and the loop of the game. `make bdd` passes
- [x] 4.3 Scenarios for `n`, `s`, `u`, `l`, `q`, the list of moves, times, marks, check and the ends of a game; then the code. `make bdd` passes

## 5. The hires board

- [x] 5.1 Tests in `chess.rs` for the cursor, choosing, targets, dropping a choice, a click, a board seen from Black's side, and that a move redraws only its squares; then the view. `R` passes
- [x] 5.2 Tests for the question at a promotion, the side of the page, and the colors of the shell after `q`; then the code. `R` passes
- [x] 5.3 Look at pictures of a game, a chosen piece, a check and an end

## 6. Documents

- [x] 6.1 ADR 0196 (search in assembly, levels by time, draws without a claim, what was measured) and its row in `docs/adr/README.md`; the sources and the wiki of the counts in `NOTICE`. The links work
- [x] 6.2 `README.md` and `docs/c.md` name `chess`, `-t` and the keys, checked against the program
- [x] 6.3 Slides `examples`, `glance` (ADR count) and `next` (chess moves from next to landed); publish the changed files to the deck artifact and look at them

## 7. Integration

- [x] 7.1 `make check` passes, and a game is played to its end in `make run` on each board
