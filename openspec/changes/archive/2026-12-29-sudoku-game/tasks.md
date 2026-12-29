# Tasks

Each test comes before its code and is seen to fail first. `T` is `make tdd T=test/sudoku_test.c`, and `R` is `cargo test -p six-examples sudoku`.

## 1. The solver

- [x] 1.1 `examples/test/sudoku_test.c` with a reader for a puzzle of 81 characters; then `examples/lib/sudoku/solver.h` with the position, the houses, and setting a digit, which takes it from the candidates of 20 cells. `T` passes
- [x] 1.2 `find_step` and `apply_step` for a single candidate and an only place in a box, row and column: a position for each, with the cells, digits and house of the step. `T` passes
- [x] 1.3 Pointing pairs in both directions: a position for each, and one where the places rule out nothing, so that no step is found. `T` passes
- [x] 1.4 Pairs and triples, naked and hidden, by one routine: a position for each of the four, and a triple whose cells have only two candidates each. `T` passes
- [x] 1.5 X-wings in rows and in columns. `T` passes
- [x] 1.6 Guessing and going back, with levels in bank 1: a puzzle that needs a guess, one that needs two in a row, and none reported when steps are enough. `T` passes
- [x] 1.7 Count of solutions, stopped at two: none, one, two, the same digit twice, and fewer than 17 digits. `T` passes
- [x] 1.8 Grades, among them an easy puzzle with 24 digits; and for every puzzle of the suite, each step is checked against the solution. `T` passes
- [x] 1.9 Measure with `-profile` how long an easy, a medium and a hard puzzle and one with guesses take. Move setting a digit, the search for singles and the cell with the fewest candidates to `solver.asm`, with the same tests, and measure again. Write both down for the ADR

## 2. Making puzzles

- [x] 2.1 `maker.h`: a full board by chance that breaks no rule, and another one the next time; the seed is set by the test. `T` passes
- [x] 2.2 Taking digits away in pairs: an easy puzzle has 36 digits or more, and one solution by the count of 1.7. `T` passes
- [x] 2.3 Medium and hard, by attempts until the grade is right. Measure over 20 seeds for each grade, from Rust with a high `-hz`, how many cycles they take, and write it down for the ADR
- [x] 2.4 Changing the look of a puzzle: its grade and its single solution stay, for each kind of change. Then the stored puzzles, 4 easy, 4 medium and 16 hard, made by the maker itself; a test checks their grades. `T` passes
- [x] 2.5 The limit of time, set to nothing in a test: a stored puzzle in another look comes back, with the right grade. Esc ends the making. `T` passes

## 3. The game without a page

- [x] 3.1 `game.h`: enter, empty, given digits, candidates by hand, and candidates that disappear with an entry. `T` passes
- [x] 3.2 Fill in all candidates, and undo: after each kind of change, with nothing to take back, and 41 changes. `T` passes
- [x] 3.3 The same digit twice, wrong entries against the solution, and the end. `T` passes
- [x] 3.4 Hints: named without the digit, then carried out; a removal that the notes already show is skipped; a wrong note does no harm; a wrong entry; only a guess left; hints alone solve a hard puzzle. `T` passes
- [x] 3.5 The texts of the reasons: every kind of step fits in six lines of 15 characters. `T` passes

## 4. The page

- [x] 4.1 `crates/examples/tests/all/sudoku.rs`, and `lib/sudoku` in `crates/examples/src/workshop.rs`: a puzzle from a file has its digits in the right cells; then `examples/bin/sudoku.c` with the board. `R` passes
- [x] 4.2 Look at a `six -headless -screenshot` picture: small and large digits can be read, given and entered ones told apart, also in gray, and the panel fits. Measure the cycles for a cell and for the board
- [x] 4.3 `features/sudoku.feature`: a wrong argument, and files that are missing, too short, too long, with another character, without a solution, with two, and with 16 digits; then the reading of files. `make bdd` passes
- [x] 4.4 Tests for arrows, a click, digits, `P`, `A`, `F`, `C` and `U`, and that a change redraws only its cells; then the keys. `R` passes
- [x] 4.5 Tests for the choice of a grade, the sign of work, Esc while a puzzle is made, `N`, `SOLVED`, and the colors of the shell after `Q`; then the code. `R` passes
- [x] 4.6 Tests for `H` twice, for a hint dropped by another command, and for `S` to the end and stopped by a key, with wrong entries removed first; then the code. `R` passes
- [x] 4.7 A test that the page has a puzzle within 60 seconds of machine time for each grade. `R` passes

## 5. Documents

- [x] 5.1 An ADR with the next free number (steps as grades, puzzles made by the solver's own steps, the limit of time and the stored puzzles, what was measured) and its row in `docs/adr/README.md`. The links work
- [x] 5.2 `README.md`, `docs/c.md` and `docs/text-h.md` name `sudoku`, with its keys and the form of a file, checked against the program
- [x] 5.3 Slides `examples`, `glance` (ADR count) and `next` (sudoku moves from next to landed); publish the changed files to the deck artifact and look at them

## 6. Integration

- [ ] 6.1 `make check` passes, and a puzzle of each grade is played in `make run`, one of them to its end by hand and hints
