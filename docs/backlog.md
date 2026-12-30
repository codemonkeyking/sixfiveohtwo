# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 4, a game of nations like *Conquer* | Large | Asked for on 2026-12-27; feasible when smaller than the original |

## Items

Most items are from the review of 2026-12-27, which came after ADR 0168. Its bugs are fixed.

4. **A game of nations like *Conquer*.** *Conquer* by Ed Barlow and Adam Bryant (Usenet, 1987) is a game for many players on Unix terminals. Each leads a nation of humans, elves, dwarves or orcs on a map of sectors: people work farms, mines and towns, gold pays for armies and fleets, food prevents revolts, and there are diplomacy, magic, monsters and sieges. All give orders, then the world is updated for a turn. Here one person mostly plays against nations of the machine.
    - **What there is.** The [source of version 4](https://github.com/vejeta/conquer) has its rules in the help files `txt0` to `txt5`, and its permissions: the authors agreed to the GPL (Bryant in 2011, Barlow in 2016), and the release is GPL 3 or later. Use the ideas with code, text, name and numbers of our own, so that this license does not come with them; name the game in `NOTICE`. `npc.c` shows what its computer nations think about: which sectors to take, where to defend, and when to make peace or war.
    - **Feasible, but smaller.** The original is 24,000 lines of C, with up to 35 nations of 50 armies each, and 16 bytes or more for a sector. A map of 64×40 sectors at 8 bytes takes 20 KB, which fits in a bank beside the program; 6 nations of 16 armies at 8 bytes take under 1 KB. A turn may take some seconds, so the search of the machine is no problem. The size of the program is: it needs segments ([ADR 0091](adr/0091-mini-c-overlays.md)) or parts that load each other.
    - **In steps.** First the map, sectors, food, gold, armies and battles against 3 nations, in text mode with the keys of `vi`, and a saved game. Then diplomacy and sieges. Then fleets, magic and monsters, if the game is good without them. Leave out mail, passwords and the administrator.
