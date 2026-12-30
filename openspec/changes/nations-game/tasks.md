# Tasks

Each test comes before its code and is seen to fail first. `T name` is `make tdd T=test/realms_name_test.c`, and `R` is `cargo test -p six-examples realms`.

## 1. The land

- [x] 1.1 `examples/test/realms_land_test.c`, then `examples/lib/realms/land.h` with the byte in memory, the record in bank 2, reading and writing a sector and a row, and own chance: what is written comes back, neighbors at the edges, the same seed gives the same numbers. `T land` passes
- [x] 1.2 The map by chance: water at the edges, all terrains, four towns joined by land and 14 apart, soil and ore near each, over 20 seeds. `T land` passes. Measure the cycles for a map, and look at a printed one
- [x] 1.3 Sight: within two sectors of land and armies, terrain and owner as last seen, armies only while in sight. `T land` passes

## 2. Orders

- [x] 2.1 `examples/test/realms_rules_test.c`, then `rules.h` with the use of a sector: each use on each terrain, its price, not mine, not enough gold, and nothing changed after a refusal. `T rules` passes
- [x] 2.2 Raising soldiers: people and gold, joining an army, no moves in that season, too few people, 16 armies. `T rules` passes
- [x] 2.3 Moving, joining and splitting: costs of terrain, elves in the forest, water, the edge, too few moves, an enemy in the sector, the smaller number of moves, a split with 16 armies, and 9,999 soldiers at most. `T rules` passes

## 3. The season

- [x] 3.1 Battles: ten to one, better ground, attack of orcs, dwarves in the hills, three realms in a sector, losses of the winner, and retreat or the end of an army. `T rules` passes
- [x] 3.2 Taking land: 19 and 20 soldiers, a town with a tenth and with fewer, use and people afterwards, and a realm without a town that is gone. `T rules` passes
- [x] 3.3 Food, gold and the forecast, which agree to the last unit for each people. `T rules` passes
- [x] 3.4 Growth with its limits and the way to neighbors, hunger with revolts, and debt: exactly at the limit, a quarter and a half at most, the first town never in revolt. `T rules` passes
- [x] 3.5 Points and the end of the game, in all three ways. `T rules` passes

## 4. The machine's realms

- [x] 4.1 `examples/test/realms_minds_test.c`, then `minds.h` with use and raising: food short, gold short, rich, and never more soldiers than can be paid. `T minds` passes
- [x] 4.2 Moving: free land, a town in danger, a stronger enemy avoided, a weaker one attacked, water in the way, two armies with two goals. `T minds` passes
- [x] 4.3 Measure a season with four realms of 16 armies and all land taken, with `-profile`. When it takes more than 15 seconds, make it faster as design.md says, and measure again. Write both down for the ADR
- [x] 4.4 `crates/examples/tests/all/realms.rs`, and `lib/realms` in `crates/examples/src/workshop.rs`: the machine plays all four realms for 40 seasons, each that exists has grown, and there was a battle. Then 20 whole games with a high `-hz`, counted by winner and length, and the numbers corrected until no people wins more than half. `R` passes; the counts go into the ADR

## 5. The page

- [x] 5.1 Tests for the map, the panel, scrolling and the keys of the cursor; then `examples/bin/realms.c` with them. `R` passes, and a key takes less than a tenth of a second
- [x] 5.2 Tests for the views, and that a change redraws its cells; then `V`. Look at a `six -headless -screenshot` picture of each view, also in gray. `R` passes
- [x] 5.3 Tests for `F`, `M`, `T`, `R`, `m`, `s`, `w` and `b`, with a refusal and its message for each order; then the keys. `R` passes
- [x] 5.4 Tests for `E`, the name of the realm that thinks, and messages that do not fit at once; then the code. The full world of 4.3 takes at most 20 seconds from key to key. `R` passes
- [x] 5.5 `features/realms.feature`: a wrong argument, the question at the start and Esc at it, `?`, and the colors of the shell after `:q!`; then the code. `make bdd` passes
- [x] 5.6 Tests for the end of a game: won, lost, and season 100. `R` passes

## 6. The saved game

- [x] 6.1 Tests for `:w`, `:q`, `:wq`, `:q!` and another command; then the `:` line. `R` passes
- [x] 6.2 Tests that a game saved and loaded goes on as one that was not left, and that an ended game removes its file; then the files, with `examples/lib/realms/game` and `new` in `.gitignore`. `R` passes
- [x] 6.3 Tests for a short file, a changed byte, another version, and a file that cannot be written; then the checks. `R` passes

## 7. Documents and integration

- [x] 7.1 An ADR with the next free number (a sector in two places, the machine knows the map, what was measured, the counts of the games, what comes later) and its row in `docs/adr/README.md`; `realms` in `NOTICE`, `README.md` and `docs/c.md`, with keys and rules checked against the program; the slides `examples`, `glance` (ADR count) and `next`, published to the deck artifact and looked at
- [ ] 7.2 `git add -N` for the new files, `make check` passes, and a game is played in `make run` for 20 seasons, saved and gone on with

## Workflow follow-up

- The backlog item for diplomacy and sieges can start when this change is archived.
