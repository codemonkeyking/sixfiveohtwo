# Proposal

## Why

The games of this machine play against a person or test the hands. None helps a person to think. Sudoku can: a solver that reasons in steps, as a person does, can say what the next step is and why, and it can tell an easy puzzle from a hard one.

## What Changes

- A new C program, `sudoku`: it makes easy, medium and hard puzzles with one solution each, and shows them on a hires board.
- `sudoku file` takes a puzzle from a text file instead, and refuses one without exactly one solution.
- A solver that reasons with single candidates, only places, pointing pairs, pairs, triples and X-wings, and guesses only when none of them helps.
- The grade of a puzzle is the hardest step that it needs.
- The person sets digits and small candidates, fills in all candidates, highlights a digit, checks for wrong entries and takes changes back.
- Hints in two parts: first the step and why it holds, then what it does. The solver can also finish the puzzle, a step at a time.

Out of scope: a board on the text page, saved games, a clock or best times, printing, other sizes and variants, and steps beyond the X-wing.

## Capabilities

### New Capabilities

- `sudoku-game`: the puzzles and their grades, the solver's steps, the board with its notations, hints, and solving by the machine.

### Modified Capabilities

None.

## Impact

- New: `examples/bin/sudoku.c`, `examples/lib/sudoku/`, `examples/test/sudoku_test.c`, `features/sudoku.feature`, `crates/examples/tests/all/sudoku.rs`, an ADR
- Changed: `crates/examples/src/workshop.rs` (the directories that tests copy), `README.md`, `docs/c.md`, `docs/text-h.md`, the slides `examples`, `glance` and `next`
- No change to the ROM, the kernal, the memory map or the C library, and no new dependency
