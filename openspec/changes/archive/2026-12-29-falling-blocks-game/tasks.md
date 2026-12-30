# Tasks

Each test comes before its code and is seen to fail first. `T` is `make tdd T=test/quarry_test.c`.

## 1. Rules, tested in the machine

- [x] 1.1 `examples/test/quarry_test.c` and `examples/bin/quarry.c` with the table of stones and `fits()`: every kind has four joined blocks in each turn, no two kinds are alike, and walls, floor and stones stop one. `T` passes
- [x] 1.2 Moves and `turn_stone()` with its four other places: at walls, in a gap, four turns. `T` passes
- [x] 1.3 Landing and `clear_rows()`: none, one, two apart, four, and the top row. `T` passes
- [x] 1.4 `points()`, the stop at 65535, levels and `interval()`, up to level 10. `T` passes
- [x] 1.5 `place_score()`: empty list, middle, equal scores, a full list, 0 points. `T` passes

## 2. The game on the page

- [x] 2.1 `features/quarry.feature`: opening screen, first key, next stone; then drawing and the start. `make bdd` passes
- [x] 2.2 Scenarios for moving, turning, falling by itself, landing and dropping; then the loop. `make bdd` passes
- [x] 2.3 Scenarios for pause, end of a game, Return and quitting; then the code. `make bdd` passes
- [x] 2.4 `crates/examples/tests/all/quarry.rs`: sounds of a landing, rows, a level and the end, and the time between falls at levels 1 and 10; then the sounds. `cargo test -p six-examples quarry` passes
- [x] 2.5 Look at `six -headless -screenshot` pictures of the opening screen, a game and a pause; the kinds can be told apart, and also in gray

## 3. Best scores

- [x] 3.1 `Disc` takes a list of places to write; the tests of `rails` still pass
- [x] 3.2 Tests in `quarry.rs`: a name is kept over a restart, Backspace and Esc, a score that is too low, a damaged and a short file, a disc that cannot be written; then reading, asking and writing. The tests pass
- [x] 3.3 `examples/lib/quarry.best` in `.gitignore`; `git status` is clean after a game in `make run`

## 4. Documents

- [x] 4.1 ADR 0195 (name, look and size of the game, and why) and its row in `docs/adr/README.md`; an entry in `NOTICE`. The links work
- [x] 4.2 `README.md` and `docs/c.md` name `quarry` and its keys, checked against the program
- [x] 4.3 Slides `examples`, `glance` (ADR count) and `next` (falling blocks moves from next to landed); publish the changed files to the deck artifact and look at them

## 5. Integration

- [x] 5.1 `make check` passes, and `quarry` is played in the shell (`six -root`, without a window) from the first key to a name in the list
