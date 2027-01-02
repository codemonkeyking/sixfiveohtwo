# Proposal

## Why

A person who played `ages` could not tell what sails are for, as there are no boats, and islands stay empty. Gold comes only from barbarians and buys nothing. The change `discoveries-game-more` planned all of this and was split after its fourth group, so that what is built could be merged.

## What Changes

- **More to build**: three more buildings, and six wonders, of which there is one each in the world.
- **Gold**: cities earn it, and it buys what a city is building. **Traders** join two cities of a people with a route that earns more.
- **Boats**: galleys and ships carry units over water, so islands can be settled. The rivals settle them too. So sails have a use that one can see, and the game names all that a discovery gives.
- Numbers corrected with whole games, also for how fast the rivals grow.
- **BREAKING**: games saved by the version before are refused, with the message that is there already.

Out of scope: peace, treaties and trade with rivals, attacks of the rivals over the sea, railways, sound and the mouse. All names, effects, pictures and numbers are our own, under the rules for sources of the first step.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `discoveries-game`: boats, rivals at sea, more buildings, wonders, gold, buying and trade routes, and news that names all that a discovery gives.

## Impact

- `examples/lib/ages/`, `examples/bin/ages.c`, the three suites `examples/test/ages_*_test.c`, `crates/examples/tests/all/ages.rs`, `features/ages.feature`
- An ADR, `README.md`, `docs/c.md`, the slides `examples`, `glance` and `next`
- No change to the ROM, the kernal or the memory map, and no new dependency
