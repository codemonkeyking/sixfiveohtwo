# 200. Sudoku with a solver that reasons

Date: 2026-12-29

## Status

Accepted

## Context

The owner asked for sudoku that makes puzzles of three grades, helps to solve them by hand, and solves them itself, with hints that say why a step holds. A search by trial would solve any puzzle, but it can explain nothing and says nothing of how hard a puzzle is for a person.

## Decision

- **One solver does everything.** It knows single candidates, only places, pointing pairs, pairs, triples and X-wings, and takes the first that helps. It guesses only when none does. A step is a record that is found first and applied then, so hints, solving and grades cannot disagree.
- **The grade is the hardest step that is needed**: easy for singles and only places, medium for pointing pairs and pairs, hard for triples and X-wings. The number of given digits says little: a puzzle with 24 can be easy.
- **A puzzle is made with the solver's own steps.** Each holds in every solution, so a puzzle that they complete has only one, and no count is needed. Digits go in opposite pairs while the easy steps still suffice, then one by one until a step of the grade is needed. Rejected: removing digits by a count of solutions and grading afterwards, which often ends in a guess.
- **Hard puzzles are stored ones in another look**, with digits, rows and columns exchanged and perhaps turned over. An attempt at a hard one takes 20 seconds and succeeds in 1 of 100, so a person would nearly always wait for nothing. The 16 stored ones come from this maker, run for longer. Easy and medium ones are made on the spot, with stored ones after 45 seconds.
- **A puzzle from a file must have one solution.** With fewer than 17 digits it cannot ([McGuire and others, 2012](https://arxiv.org/abs/1201.0749)), so it is refused before the search.
- **Hints do not trust the person's candidates.** They keep a set of their own of what is ruled out. The person's are read only to skip a step that they show already.
- **The inner loops are in assembly** ([ADR 0177](0177-assembly-and-interrupts-in-c-programs.md)), and what a step means stays in C. `examples/lib/sudoku` has the solver, the maker and the game, which know neither page nor keys.

## Consequences

- What solving takes at 1.023 MHz:

| Puzzle | Cycles | Seconds |
| --- | --- | --- |
| Easy, 23 digits | 125,000 | 0.12 |
| Medium | 369,000 | 0.36 |
| Hard, with an X-wing | 1,201,000 | 1.2 |
| Two guesses | 1,114,000 | 1.1 |

- With the inner loops in C, these puzzles together took about forty times as long.
- An easy puzzle is made in about 3 seconds. An attempt at a medium one takes 14 seconds, and 20 of 52 succeeded, so about one medium puzzle in four is a stored one.
- A hard puzzle has one of 16 patterns. A person who knows them all could notice.
- Steps beyond the X-wing are not known. A puzzle from a file that needs one has the grade `GUESS`, and a hint says that only a guess is left.
