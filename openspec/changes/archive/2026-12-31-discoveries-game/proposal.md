# Proposal

## Why

`realms` is a game of land and armies on the text page. The machine has no game in which a person builds up cities and learns, from the first tools to the steam engine, on a map with pictures. The idea comes from *OpenCiv*, a game for the browser.

## What Changes

- A new C program, `ages`: one person leads a people against one people of the machine, on a hires map with pictures of 16×16 pixels, with keys as in `vi`.
- A new map by chance for each game, 64×40 sectors, of which a person sees only what their people has reached.
- Settlers found cities. A city works the land around it, grows, and builds units and five kinds of buildings.
- A tree of 20 discoveries, in the order of the history of technology. Each gives a unit, a building or more from the land, and has a sentence of our own about it.
- Nine kinds of units, which move, fight and take cities.
- The game ends when one people has no city, when one makes the steam engine, or after 200 turns. It can be saved.

This is the first of two steps. Out of scope here, and kept in the backlog: more rivals, barbarians, wonders and more buildings, trade and gold, boats, and work on the land by settlers. Five buildings are in this step already, because discoveries would give little without them.

The rules, texts, tree and pictures are our own. Numbers begin from those of C-evo, which is in the public domain, and are corrected by games of the machine. `NOTICE` names OpenCiv for the idea and C-evo for the numbers. Nothing is taken from OpenCiv's tables, which follow Civilization V, nor from Freeciv, Unciv or the Historical Tech Tree.

## Capabilities

### New Capabilities

- `discoveries-game`: the map and its pictures, cities, discoveries, units and battles, the machine's people, the keys, the end, and the saved game.

### Modified Capabilities

None.

## Impact

- New: `examples/bin/ages.c`, `examples/lib/ages/`, tests `examples/test/ages_*_test.c`, `crates/examples/tests/all/ages.rs`, `features/ages.feature`, an ADR
- Changed: `crates/examples/src/workshop.rs` and `disc.rs` (what tests copy and may write), `crates/examples/tests/all/main.rs`, `.gitignore` (the saved game), `NOTICE`, `README.md`, `docs/c.md`, the slides `examples`, `glance` and `next`
- `realms` stays as it is
- No change to the ROM, the kernal, the memory map or the C library, and no new dependency
