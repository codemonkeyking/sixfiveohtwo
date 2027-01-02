# Tasks

Each test comes before its code and is seen to fail first. `T name` is `make tdd T=test/ages_name_test.c`, and `R` is `cargo test --release -p six-examples ages`. After each group all of them pass, and the free bytes below `$7800` (with `MCBSS`) are written down; below 1 KB, make room first.

## 1. Room and time

- [x] 1.1 Move the names of cities, items and discoveries and the long lines of the pages to `words` and bank 3, with a test that each is read right. `R` passes with the same pages as before
- [x] 1.2 Move rules that only segments call, outside of loops, into segments. At least 3 KB are free, and `R` still holds both limits of time
- [x] 1.3 Test that the choice of land in assembly gives the same as that in C for 200 cities by chance; then the assembly. `T rules` passes, and a choice takes at most 27,000 cycles, or the ADR says how many
- [x] 1.4 Test that the slowest keys of the full world take at most 70,000 cycles; then the rows of the map in assembly. `R` passes, with the same pictures as before

## 2. Peoples

- [x] 2.1 Tests for four places on 20 maps, and for lists of 48 cities and 136 units with the limits of 12 and 24; then the lists, `land.h` and the assembly that searches them. `T land` passes
- [x] 2.2 Tests for the rules with four peoples: whose unit, taking a city from a third people, the land of a city, one people gone, and all ends; then the rules without `1 - who`. `T rules` passes
- [x] 2.3 Tests for scouts, and for minds with several foes: the nearest city of any other people, the danger from all, scouts that find a people, and war with two soldiers; then the code. `T rules` and `T minds` pass
- [x] 2.4 Tests for five colors and marks, also in gray, names of peoples in the panel and news, and the last page with four rows; then the screen. `R` passes, and both keys stay within 80,000 cycles in a full world
- [x] 2.5 Measure the end of a turn in the full world with `-profile`; make it faster as design.md says when it takes more than 9 million cycles, which leaves room for what follows. Write all down for the ADR
- [x] 2.6 Tests for the treasury, for four guards inland and the gold for beating a barbarian; then the code. `T rules` and `T minds` pass
- [x] 2.7 Tests for landings: none before turn 20, where, at most eight, plunder, a city of size 1, and that barbarians never hold a city; then the code. `T rules` and `T minds` pass
- [x] 2.8 The test of 20 games for 30 turns in which the peoples meet and fight, run in parallel; then the numbers that it needs. `R` passes

## 3. Battles

- [x] 3.1 Tests for spearmen against riders, support, veterans, and that the word for the chances fits 100 battles with each of them; then `strength`. `T rules` passes
- [x] 3.2 Tests that the machine seeks support and does not ride against spears; then the code. `T minds` passes
- [x] 3.3 Tests for the battle on the screen, a key that skips it, its three seconds, the question with what helps each side, and veterans in the panel; then the screen. `R` passes, with a recording looked at
- [x] 3.4 The person plays this state for 40 turns in `make run` and says how meeting and fighting are now; the plan changes with it. They played nearly 60: battles are good, rivals are quite prolific, units should get their health back (4.7), and roads come next

## 4. Roads and work on the land

- [x] 4.1 Tests for moves in thirds with all costs as before; then the code. `T rules` passes
- [x] 4.2 Tests for roads: where, the wheel, two turns, steps along them and through cities, and other peoples on them; then the plane of bits and the order. `T rules` passes
- [x] 4.3 Tests for fields and mines: where, with what discovery, four turns, called away, and what the sector then gives; then the bit, the order and the table of 32 kinds of sector. `T rules` passes
- [x] 4.4 Test that settlers of the machine without a place for a city join its cities by road and improve sectors that they work; then the code. `T minds` passes
- [x] 4.5 Tests for going far: around water, arriving, no way, somebody in sight, and along roads that lead all the way; then the order. `T rules` passes
- [x] 4.6 Tests for the keys `I`, `O` and `G`, their messages, and the 5 pictures of worked land and 31 of roads, which all differ; then pictures, keys, panel and help. `R` passes with both keys within 102,300 cycles when every sector has a road, and a screenshot is looked at
- [x] 4.7 Tests for rest: two health in a turn, four in a city, the order that lasts until the unit is healthy or somebody comes, its key `r`, and the panel that says so; then the code. `T rules` and `R` pass

## 5. Close this step

Boats, gold, trade and the balance of whole games, once groups 5 to 8 here, are now the change `discoveries-game-boats-and-trade`.

- [x] 5.1 ADR 0208 and its row; `README.md` and `docs/c.md`, with keys checked against the program; the slides `examples`, `glance` and `next`, published to the deck artifact
- [x] 5.2 `make check` passes, run on the archived state

## Workflow follow-up

- When archiving, change the purpose of the main spec from "a people that the machine leads" to three, as a delta cannot.
