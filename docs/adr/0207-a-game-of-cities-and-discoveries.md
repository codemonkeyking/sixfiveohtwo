# 207. A game of cities and discoveries

Date: 2026-12-30

## Status

Accepted

## Context

The backlog asked for a game of cities and discoveries, inspired by [OpenCiv](https://github.com/RyanGrieb/OpenCiv): settlers found cities on an unknown map, cities build, and a tree of discoveries leads to later ages. One person plays against a people of the machine. `realms` ([ADR 0204](0204-a-game-of-nations.md)) was measured first: its resident code takes 17,444 bytes of the 28,160 up to `$7800`, and its turn of a full world 18.2 million cycles.

## Decision

- **A program of its own, `ages`.** Cities, a tree and units of many kinds replace nearly all rules of `realms`, and its page is text while this one is hires. Ideas are copied from there, not shared: the map by chance, a sector in a byte, orders that return a reason, and a saved game that is read again before it takes the place of the old one.
- **Rules have no screen, keys or time.** `examples/lib/ages/` has the map, the rules and the minds, which C tests call. The person and the machine give the same orders through the same functions, at the same prices. The machine does know the whole map.
- **No gold and no work on the land.** Land gives food, work and knowledge. A unit above two for each city costs a work in each turn. Discoveries raise what land gives. Gold can come with trade.
- **The tree is ours**, 20 discoveries in the order of the history of technology, checked against dates in public sources: the [timeline of inventions](https://en.wikipedia.org/wiki/Timeline_of_historic_inventions) for most, the [Moscow papyrus](https://en.wikipedia.org/wiki/Moscow_Mathematical_Papyrus) for geometry, [Jerwan](https://en.wikipedia.org/wiki/Jerwan) for aqueducts, and [Jericho](https://www.worldhistory.org/article/951/early-jericho) for walls. Early dates are contested, and regions differ. The stirrup is the least certain. Its sentences are ours too.
- **Numbers began as those of C-evo**, which is in the public domain, for terrain only, and games of the machine corrected them. Tables and pictures of OpenCiv are not used, as they follow another game, and no code, text or table of Freeciv or Unciv.
- **The pictures were drawn for this game**, 21 of 16×16 pixels in `pictures.asm`. The two peoples differ in color and in a mark that is bright for one and dark for the other.
- **What is said rarely is in a file.** The sentences and the help are lines of `lib/ages/words`. With them in memory the program did not fit.
- **Rare orders are in segments of their own**: founding and taking a city, and a battle. The search for a way around water uses the table that the map maker needs.
- **What is asked most is in assembly**, in `fast.asm` and `way.asm`: chance, distance, sight, the search for units and cities, and the way around water.
- **Only what changes is drawn.** After a step that is the land newly in sight and the units that left it. A test compares the page after every step with a whole new one.

## Consequences

- 20,341 bytes of code and texts and 7,281 of data stay in memory, and 538 are free below `$7800`. The next step has to move more into segments.
- With two peoples of 16 cities and 32 units each, the end of a turn takes 5.6 million cycles, 5.5 seconds, of the 10 that the spec allows. It was 11.8 million before the search for foes and for cities near a sector went to assembly.
- The slowest cursor key takes 95,380 cycles and the slowest step of a unit 101,334, both when that crowded map scrolls diagonally, of the 102,300 in a tenth of a second. There is hardly room for more in a picture. Tests keep both limits.
- A new game begins after 11.4 million cycles, 11 seconds, most of them for the map. A line says so meanwhile.
- 24 games of the machine against itself: 14 for the one side and 10 for the other. All ended with the steam engine, in turns 113 to 139, after 0 to 5 cities had changed hands on a side. None ended by conquest or in turn 200. The machine attacks to win cities, but it does not give up learning for a war, and a people that is behind still has several cities when the other one is done. A person can win by conquest, and tests reach all three ends. So we kept the numbers.
- These games show that neither side is too strong. They do not show whether the game is fun.
- Whoever changes what is saved changes the mark, and older games are refused.
- After a change of `pictures.asm`, `asm lib/ages/pictures.asm` in the shell makes the file, and a test compares both.
