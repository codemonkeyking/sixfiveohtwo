# Proposal

## Why

Unix terminals of the early 1990s had many games of falling blocks, and the 80×24 text page suits one. The examples have only `snake` as an action game in text mode, and no small one that keeps its best scores.

## What Changes

- A new C program, `examples/bin/quarry.c`, run as `quarry`: cut stones of four blocks fall into a pit, and full rows go away.
- Keys to move, turn, lower and drop a stone, to pause and to quit.
- The next stone, a score, the rows and a level are beside the pit. Each level is faster.
- The best eight scores, with names, stay in a file.
- The name, look, numbers and code are its own.

Out of scope: hires graphics, music, two players, a joystick, a preview of where a stone will land, and changes to `snake`, which stays simple ([ADR 0148](../../../docs/adr/0148-refreshed-examples.md)).

## Capabilities

### New Capabilities

- `falling-blocks-game`: the pit and its stones, the keys, rows, score and levels, the end of a game, and the list of best scores.

### Modified Capabilities

None.

## Impact

- New: `examples/bin/quarry.c`, `examples/test/quarry_test.c`, `features/quarry.feature`, `crates/examples/tests/all/quarry.rs`, ADR 0195
- Changed: `crates/examples/src/disc.rs` (the tests' disc takes files of this game too), `.gitignore`, `NOTICE`, `README.md`, `docs/c.md`, the slides `examples`, `glance` and `next`
- No change to the ROM, the kernal, the memory map or the C library, and no new dependency
