# Proposal

## Why

A person who played more than 50 turns of `ages` hardly met another people, did not find the fighting exciting, could not tell what sails are for, and missed roads. Games of the machine confirm the first point: in 12 of them the first rival came in sight in turns 52 to 85, and the first battle in turns 59 to 89, while games end around turn 113 to 139.

## What Changes

- **Three rivals** instead of one, at war with the person and with each other, and **barbarians**, who stand guard inland from the start and later land on the coast and plunder. Each people begins with **scouts** too, so that peoples meet by turn 30.
- **Battles to watch and to plan**: a battle is shown round by round. Spearmen are strong against riders, units beside the defender help the attacker, and winners become veterans. Rivals go to war earlier.
- **Roads**, on which a step takes a third of a move, and an order to **go to** a place over several turns. **Rest**, which gives units their health back, as an order that one can see.
- **Work on the land**: settlers make fields and mines, and the roads.
- A people has at most 12 cities and 24 units, instead of 16 and 32, so that a turn with four peoples stays below 10 seconds.
- **BREAKING**: games saved by the first version are refused, with the message that is there already.

Out of scope: boats, more buildings, wonders, gold from cities and trade, which are the change `discoveries-game-boats-and-trade`; peace, treaties and trade with rivals, attacks of the rivals over the sea, units that shoot from afar, railways, destroying fields and roads, sound and the mouse. All names, effects, pictures and numbers are our own, under the rules for sources of the first step.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `discoveries-game`: four peoples and barbarians, an early meeting, battles with tactics that are shown, roads, orders to go far, rest, and work on the land; new limits for cities and units; the time of a turn, the map and the end for four peoples.

## Impact

- `examples/lib/ages/` (all files, with `pictures` and `words`), `examples/bin/ages.c`, the three suites `examples/test/ages_*_test.c`, `crates/examples/tests/all/ages.rs`, `features/ages.feature`
- An ADR, `README.md`, `docs/c.md`, `docs/backlog.md`, the slides `examples`, `glance` and `next`
- `<sixpage.h>`, a smaller header for the same library, with `docs/mini-c.md` and `docs/six-h.md`
- No change to the ROM, the kernal, the memory map or the code of the C library, and no new dependency
