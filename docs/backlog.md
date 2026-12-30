# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 5, the message for a long branch without a target | Small | A bug; it makes a random test fail for some seeds |
| 2 | item 4, a game of nations like *Conquer* | Large | Asked for on 2026-12-27; feasible when smaller than the original |

## Items

Most items are from the review of 2026-12-27, which came after ADR 0168. Its bugs are fixed. Item 5 is a bug found on 2026-12-29, in the work on ADR 0203.

4. **A game of nations like *Conquer*.** *Conquer* by Ed Barlow and Adam Bryant (Usenet, 1987) is a game for many players on Unix terminals. Each leads a nation of humans, elves, dwarves or orcs on a map of sectors: people work farms, mines and towns, gold pays for armies and fleets, food prevents revolts, and there are diplomacy, magic, monsters and sieges. All give orders, then the world is updated for a turn. Here one person mostly plays against nations of the machine.
    - **What there is.** The [source of version 4](https://github.com/vejeta/conquer) has its rules in the help files `txt0` to `txt5`, and its permissions: the authors agreed to the GPL (Bryant in 2011, Barlow in 2016), and the release is GPL 3 or later. Use the ideas with code, text, name and numbers of our own, so that this license does not come with them; name the game in `NOTICE`. `npc.c` shows what its computer nations think about: which sectors to take, where to defend, and when to make peace or war.
    - **Feasible, but smaller.** The original is 24,000 lines of C, with up to 35 nations of 50 armies each, and 16 bytes or more for a sector. A map of 64×40 sectors at 8 bytes takes 20 KB, which fits in a bank beside the program; 6 nations of 16 armies at 8 bytes take under 1 KB. A turn may take some seconds, so the search of the machine is no problem. The size of the program is: it needs segments ([ADR 0091](adr/0091-mini-c-overlays.md)) or parts that load each other.
    - **In steps.** First the map, sectors, food, gold, armies and battles against 3 nations, in text mode with the keys of `vi`, and a saved game. Then diplomacy and sieges. Then fleets, magic and monsters, if the game is good without them. Leave out mail, passwords and the administrator.
5. **Bug: a long branch without a target gets another message than on the host.** For a line that is only `JNE`, or any other of the eight long branches ([ADR 0172](adr/0172-branches-that-grow.md)), the host assembler says `undefined label: ` with nothing behind it, and `asm` in the machine says `unknown mnemonic: JNE`. What one refuses, the other should refuse for the same reason ([ADR 0169](adr/0169-both-assemblers-refuse-alike.md)).
    - **To see it.** `RANDOM_SEED=23 cargo test --release -p six-examples --test all random::odd_lines`, or seed 33. The usual seed does not write the line, so the gates pass.
    - **To settle.** A bare `BNE` gets `undefined label: ` from both, so the least change is that `asm` says it for the long ones too; a message that the target is missing would be better for all. Add the lines to the fixed cases of the test, so that it does not depend on the seed.
