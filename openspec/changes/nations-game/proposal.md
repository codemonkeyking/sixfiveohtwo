# Proposal

## Why

The games of this machine are short or are played on a board. None lets a person build something up over an evening. A game of nations does, in the manner of *Conquer* (Usenet, 1987): land, people, food, gold and armies, against nations that the machine leads.

## What Changes

- A new C program, `realms`: one person leads a realm of humans, elves, dwarves or orcs against three realms of the machine, on the text page with keys as in `vi`.
- A new map by chance for each game, 64×40 sectors, of which a person sees only what the realm has reached.
- Sectors are farms, mines or towns. People work them, eat and multiply; hunger and debt have a price.
- Armies are raised in towns, move, split, join, fight and take land. Nobody can see how a battle will end, only what is likely.
- All give orders, then the world is updated for a season. The machine's realms follow the same rules.
- The game ends when one realm is left or after 100 seasons, and can be saved.

This is the first of three steps. Out of scope here, and kept in the backlog: diplomacy and sieges, then fleets, magic and monsters. Until there is diplomacy, every realm is at war with every other. Out of scope for good: several persons, mail, passwords and an administrator.

The rules, names, numbers and texts are our own. *Conquer* is under the GPL, so no code, text or table of it is used; `NOTICE` names it as the source of the idea.

## Capabilities

### New Capabilities

- `nations-game`: the map, the economy of a realm, armies and battles, the machine's realms, the page and its keys, the end, and the saved game.

### Modified Capabilities

None.

## Impact

- New: `examples/bin/realms.c`, `examples/lib/realms/`, tests `examples/test/realms_*_test.c`, `crates/examples/tests/all/realms.rs`, `features/realms.feature`, an ADR
- Changed: `crates/examples/src/workshop.rs` (the directories that tests copy), `.gitignore` (the saved game), `NOTICE`, `README.md`, `docs/c.md`, the slides `examples`, `glance` and `next`
- No change to the ROM, the kernal, the memory map or the C library, and no new dependency
