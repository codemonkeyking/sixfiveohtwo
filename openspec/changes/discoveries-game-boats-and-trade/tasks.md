# Tasks

Each test comes before its code and is seen to fail first. `T name` is `make tdd T=test/ages_name_test.c`, and `R` is `cargo test --release -p six-examples ages`. After each group all of them pass, and the free bytes below `$7800` (with `MCBSS`) are written down; below 1 KB, make room first. 1,480 are free at the start, so group 1 begins with making room.

## 1. Boats

- [ ] 1.1 Tests for boats: where they go and are built, boarding, a full boat, landing, no attack from aboard, battles on the water, cargo lost, and who is disbanded; then the code. `T rules` passes
- [ ] 1.2 Tests for the way on water, for islands as places for cities, and for a people that settles another island within 60 turns; then the code. `T land` and `T minds` pass
- [ ] 1.3 Tests for leading a boat with units aboard by key, the messages, what the panel says of who is aboard, and all that sails give in the news and the tree; then the screen. `R` passes

## 2. Gold and buildings

- [ ] 2.1 Tests for the gold of a city and buying, with its price and refusal; then the code. `T rules` passes
- [ ] 2.2 Tests for market, harbor and school; then the code. `T rules` passes
- [ ] 2.3 Tests for wonders: once in the world, another was faster, taken and destroyed with the city, and the use of each of the six; then the code. `T rules` passes
- [ ] 2.4 Tests for what the machine buys and when it builds the new things; then the code. `T minds` passes
- [ ] 2.5 Tests for both pages of the list, `$`, the treasury in the panel, and the tree with what is new; then the screen. `R` passes

## 3. Trade

- [ ] 3.1 Tests for routes: too near, what they earn, a second one, either city lost; then traders and the order in the rules. `T rules` passes
- [ ] 3.2 Tests for traders of the machine; then the code. `T minds` passes
- [ ] 3.3 Tests for the key `R`, its messages, the picture and the page of a city; then the screen. `R` passes

## 4. The whole game

- [ ] 4.1 Tests that a saved game with roads, units going far, routes, wonders, boats with cargo and work half done goes on as if not left, and that one of the first version is refused; then the mark and the new parts. `R` passes
- [ ] 4.2 24 whole games in parallel, counted by winner, who led in turn 60, kind of end, length, wonders, routes and cities on islands, and the numbers corrected, also for how fast rivals grow, which the person called quite prolific. `R` passes; the counts go into the ADR
- [ ] 4.3 Measure the full world and both keys again, with barbarians, roads and boats. `R` holds the limits of the spec
- [ ] 4.4 `features/ages.feature` for what the shell sees of the change, such as the help with the new keys; then the code. `make bdd` passes
- [ ] 4.5 An ADR with the next free number and its row in `docs/adr/README.md`; `README.md` and `docs/c.md`, with keys checked against the program; the slides `examples`, `glance` (ADR count) and `next`, published to the deck artifact and looked at
- [ ] 4.6 `make check` passes, and the person plays 50 turns in `make run`, settles an island, saves, and goes on
