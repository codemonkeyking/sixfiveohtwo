# Tasks

Each test comes before its code and is seen to fail first. `T name` is `make tdd T=test/ages_name_test.c`, and `R` is `cargo test -p six-examples ages`. After each group, read the size of main memory and segments from the image, and stop to make room when less than 1 KB is left.

## 1. The land

- [x] 1.1 `examples/test/ages_land_test.c`, then `examples/lib/ages/land.h` with the byte of a sector, the plane in bank 3, neighbors in eight directions with the edges, and own chance; `lib/ages` in `crates/examples/src/workshop.rs`. `T land` passes
- [x] 1.2 The map by chance: water at the edges, all terrains and rich sectors, two places joined by land, 20 apart, each feeding three citizens, over 20 seeds. `T land` passes. Measure the cycles for a map, and look at a printed one
- [x] 1.3 Sight: within two sectors, or three with lenses, land and cities as last seen, units only while in sight. `T land` passes
- [x] 1.4 The worth of places for cities in bank 3, and its change around a new city. `T land` passes

## 2. Cities

- [x] 2.1 `examples/test/ages_rules_test.c`, then `tables.h` and founding in `rules.h`: land, too close, mountains, the seventeenth, a name. `T rules` passes
- [x] 2.2 The choice of land for each aim: 21 sectors, the edges of the map, no sector twice, none with a rival's unit, and gains that agree with the sum of the sectors. `T rules` passes
- [x] 2.3 Growth, the store, hunger, the last citizen, and the limits of 8 and 16. `T rules` passes
- [x] 2.4 Building: what is allowed, the cost, work left over, settlers from size 1 and 2, a building once, and the use of each of the five buildings. `T rules` passes
- [x] 2.5 Upkeep: two free for each city, one work each beyond, and who is disbanded first. `T rules` passes

## 3. Units and discoveries

- [x] 3.1 Moving: costs, the step that is always allowed, water, the edge, a rival, 32 units, guard and skip. `T rules` passes
- [x] 3.2 Battles: the best defender, 100 battles of each scenario of the spec, walls, health left, recovery, settlers, and that the word for the chances fits the results of 100 battles. Taking and destroying a city. `T rules` passes
- [x] 3.3 Discoveries: needs, cost, knowledge left over, what each gives, and that the tree has no circle and leads to steam. Check the order against dates in a public source, and write the 20 sentences. `T rules` passes
- [x] 3.4 The turn as a whole, and the end of the game in all three ways, with points. `T rules` passes

## 4. The rival

- [x] 4.1 `examples/test/ages_minds_test.c`, then `minds.h` with discoveries and what cities build: a defender first, settlers while there are places, never what cannot be paid. `T minds` passes
- [x] 4.2 Settlers and soldiers: the best place nearby, a city in danger, a stronger rival avoided, a weaker city attacked, water in the way. `T minds` passes
- [x] 4.3 Measure a turn with 16 cities and 32 units each, with `-profile`. When it takes more than 8 seconds, make it faster as design.md says, and measure again. Write both down for the ADR
- [x] 4.4 `crates/examples/tests/all/ages.rs`: the machine plays both peoples for 100 turns, as the spec says. Then 20 whole games with a high `-hz`, in parallel, counted by winner, kind of end and length, and the numbers corrected. `R` passes; the counts go into the ADR

## 5. The screen

- [x] 5.1 A test that the file `pictures` is what `pictures.asm` makes, and that all pictures differ; then the pictures. Look at a `six -headless -screenshot` of all of them, also in gray. `R` passes
- [x] 5.2 Tests for the map, the cursor, scrolling in all directions against a full redraw, and the time of a key; then `examples/bin/ages.c` with them. `R` passes
- [x] 5.3 Tests for the panel and its keys, moving a unit, `w`, `s`, `g`, `B` and refusals with their messages; then the keys. `R` passes
- [x] 5.4 Tests for the page of a city: gains, aim, and the list of what to build; then the page. `R` passes
- [x] 5.5 Tests for the tree and for the news of a discovery; then both. `R` passes
- [x] 5.6 Tests for the question before an attack, for `E` with the word that the rival thinks, for messages, and for the 10 seconds of a full world; then the code. `R` passes
- [x] 5.7 `features/ages.feature`: a wrong argument, the first page, `?`, a missing file of pictures, and the shell after `:q!`; then the code. `make bdd` passes
- [x] 5.8 Tests for the page at the end, for each kind of end. `R` passes

## 6. The saved game

- [x] 6.1 Tests for `:w`, `:q`, `:wq`, `:q!` and another command, and that a game gone on with is as one that was not left; then the `:` line and the files, with `/lib/ages/` in `disc.rs`, and `examples/lib/ages/game` and `new` in `.gitignore`. `R` passes
- [x] 6.2 Tests for a short file, a changed byte, another version, a full disk, and an ended game that removes its file; then the checks. `R` passes

## 7. Documents and integration

- [x] 7.1 An ADR with the next free number (a program of its own, what was measured, the counts of the games, no gold yet, own pictures, sources of the numbers and dates) and its row in `docs/adr/README.md`; OpenCiv, C-evo and the trademark in `NOTICE`; `README.md` and `docs/c.md`, with keys checked against the program and that the rival knows the map; the slides `examples`, `glance` (ADR count) and `next`, published to the deck artifact and looked at
- [ ] 7.2 `git add -N` for the new files, `make check` passes, and a person plays 30 turns in `make run`, saves, and goes on

## Workflow follow-up

- The backlog item for the next steps of `ages` can start when this change is archived.
