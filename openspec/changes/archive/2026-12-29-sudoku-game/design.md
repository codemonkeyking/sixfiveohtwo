# Design

## Context

See proposal.md for why, and the spec for steps, grades and keys. What shapes the approach:

- 1.023 MHz, and `mcc` makes slow code. Assembly beside C is established ([ADR 0177](../../../../docs/adr/0177-assembly-and-interrupts-in-c-programs.md)): arguments on the C stack, zero page `$D8`–`$FF`, globals as `GV_name`.
- A C program has `$0A00`–`$BAFF`. `<text.h>` takes `$AE00`–`$DDFF` of bank 1; `$4000`–`$ADFF` of it is free here. Hires page 1 is bank 2.
- `text_small` writes digits of 3×5 pixels, `text_put` 8×8. `mm_rectkey` copies a picture with a see-through color. Keys and mouse come at `k_frame()`. The left arrow and Backspace are the same key.
- `chess` has the same shape: rules in a header that tests include, assembly beside it, and a program with the page.

## Goals / Non-Goals

**Goals:**
- One solver for solving, hints, grades and making puzzles, which tests call without a page, keys or time.

**Non-Goals:**
- The fastest solver, or the fewest given digits.
- A library for boards. `chess` and `sudoku` share too little.

## Decisions

- **Files.** `examples/lib/sudoku/solver.h` (position, steps, guess, count of solutions), `solver.asm` (its inner loops), `maker.h` (puzzles) and `game.h` (entries, candidates, undo, hints). `examples/bin/sudoku.c` has the page and the keys. `sudoku_test.c` includes the first four.
- **A position is three arrays of 81 bytes**: the digit, and the candidates in 9 bits (digits 1 to 8 in one byte, 9 in another). Tables give the 27 houses of 9 cells and the row, column and box of a cell. Rejected: an `int` for each cell, as indexing by two costs more on a 6502.
- **A step is found, then applied.** `find_step` changes nothing and fills one record: kind, house, cells, digits, and the digit to set or the candidates to rule out. `apply_step` carries it out. The grade is the largest kind, the hint shows the record, and `S` repeats both. So they cannot disagree.
- **Pairs and triples are one routine with two views.** For naked ones it takes the candidates of each open cell of a house, for hidden ones the places of each open digit, and looks for 2 or 3 whose union has as many bits. X-wings use the places of a digit in rows, then in columns.
- **Guessing** takes the cell with the fewest candidates, keeps the position in bank 1, and goes back on a contradiction. The same search with single candidates and only places alone, stopped at the second solution, counts solutions for files. A file with fewer than 17 digits is refused before that: [no such puzzle has a single solution](https://arxiv.org/abs/1201.0749). So at most 64 cells are open, and 64 levels are always enough. The maker fills the three boxes of a diagonal by chance first, which leaves 54.
- **The steps prove that a solution is the only one**, since each step holds in every solution. So the maker needs no count of solutions: it fills a board by chance, takes away digits in pairs that lie opposite each other while single candidates and only places still complete it, and stops there for easy at 36 digits. For medium and hard it goes on with single digits and the steps of the grade, until one of these steps is needed. If that never happens the next attempt begins. Rejected: removing by a count of solutions and grading afterwards, which is slower and often ends in a guess; pairs with all steps, which took half as long again for the same yield.
- **The time for making has an end.** After 45 seconds the maker takes one of the stored puzzles of the grade, 4 easy, 4 medium and 16 hard, and changes its look: digits exchanged, rows and columns exchanged within their bands, bands exchanged, and turned over its diagonal. None of these changes the grade. The stored ones come from this maker, run for longer, so no puzzle of others is copied. The maker calls `k_frame()` between removals, for Esc and the display. Measured: an easy attempt takes 2.5 seconds and always succeeds, a medium one 15 seconds and succeeds in 35 of 100, and a hard one 20 seconds and succeeds in 1 of 100. So the program takes a stored puzzle for hard at once, and does not let a person wait for a chance of 3 in 100.
- **First in C, then in assembly.** The solver is written in C with its tests. Then it is profiled, and setting a digit, the search for singles and the search for the cell with the fewest candidates move to `solver.asm`, with the same tests. The other steps follow only if the measurement asks for it.
- **Hints work on candidates of their own**: what row, column and box leave, less a set of what earlier hints ruled out. That set stays true for the whole puzzle, also after undo, as the solution is the only one. The person's candidates are only read to skip a step whose removals they no longer show; that step is applied to the set in silence. A cell without any candidates written shows nothing, so it does not count as seen.
- **The solution is known from the start**, from the maker or the solver. `C`, a hint after an error and `SOLVED` compare with it.
- **Undo is a ring of 40 whole states** of the person: digits and candidates, 243 bytes. Rejected: lists of changed cells, which hold more but have a different length for each command. All that one `S` did is one change.
- **Bank 1**: levels of guessing at `$4000`–`$7CBF` (64 × 243), undo at `$7D00`–`$A2F7` (40 × 243), large digits (9 × 256) at `$3000`–`$38FF` for given and `$A300`–`$ABFF` for entered ones. `$3000`–`$3FFF` is that of turned sprites, which this program has none of.
- **The page.** Cells of 21×21 pixels, with thin lines between them and thick ones between boxes, make a board of about 195×195 at the left. Small digits stand in 3×3 places. Large digits are the glyphs of the font at twice their size, drawn with `mm_rectkey`. The panel at the right has 15 characters a line for grade, mode, keys and the hint. A change redraws only its cells.
- **Colors carry no meaning alone**: a given digit has a darker cell, a wrong one a line through it, and a highlighted one a frame.

## Risks / Trade-offs

- [Hard puzzles are rare by chance] → they are stored ones in another look, 16 of them with many millions of looks each. The ADR says so.
- [A file with few digits may keep the search busy] → Esc ends the program while it checks a file. The longest of the test puzzles is measured.
- [Reasons in 15 characters are terse] → up to six lines, and the marked cells say the rest.
- [A made puzzle repeats a stored one in another look] → accepted; a person will not notice.
