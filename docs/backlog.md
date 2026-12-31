# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 1, diplomacy and sieges for `realms` | Medium | Waits for the change `nations-game`, which builds the game |
| 2 | item 2, a game of cities and discoveries, inspired by *OpenCiv* | Large | Asked for on 2026-12-29; better after `nations-game`, whose map, sight and saved game it can take over |
| 3 | item 3, mini-C for the 68000 | Large | Unblocked: the compiler has an intermediate form, and the plan is written. No program of the machine needs it |

## Items

Most items are from the review of 2026-12-27, which came after ADR 0168. Its bugs are fixed. Item 1 is what the first step of the game of nations leaves for later. Item 2 was asked for on 2026-12-29. Item 3 is the third step of the change `mcc-intermediate-form`.

1. **`realms`, the next steps.** The change `nations-game` plans the first step of a game of nations after *Conquer*: map, economy, armies, battles and a saved game against three realms of the machine, all at war with each other. It leaves room in the sector and the army for more.
    - **Diplomacy and sieges.** Peace, treaties and war between realms, which the machine's realms weigh too, and towns with walls that an army has to besiege. As before, use the ideas of *Conquer* and none of its code, text or numbers, because it is under the GPL.
    - **Then fleets, magic and monsters**, in a change of their own, if the game is good without them. Mail, passwords and the administrator stay out.
2. **A game of cities and discoveries, inspired by *OpenCiv*.** Settlers found cities on an unknown map, cities work the land around them and build units and buildings, and a tree of discoveries leads from the first tools to later ages. One person plays against peoples of the machine. The model is [OpenCiv](https://github.com/RyanGrieb/OpenCiv) by Ryan Grieb, a game for the browser in TypeScript, looked at on 2026-12-29 at commit `9ec3fa7`.
    - **What we may take, with credit in `NOTICE`.** Its code is under MIT and its pictures in `client/assets/` under CC BY 4.0. How it cuts up the problem is worth reading: `server/src/city/City.ts`, `map/GameMap.ts`, `unit/Combat.ts`, `barbarian/`, and the drawings of how units decide in `meta/behavior_trees/`. The pictures of land and units are small PNG files; the unit that was looked at has 32×32 pixels. They can be a start for hires tiles, made smaller and with fewer colors; CC BY asks for the author, the license and a note that they were changed.
    - **What we make ourselves.** Its tables in `server/config/` (discoveries, units, buildings, promotions) follow Civilization V: the comments say so, and notes in `techs.yml` come from the wiki of that game. The author can license only what is theirs, so these numbers, texts and the shape of the tree are not safe to copy. The same goes for a picture that looks like one of that game. *Civilization* is a trademark of Take-Two, so neither it nor "Civ" goes into the name.
    - **Numbers and the tree: start from C-evo.** The code of [C-evo](https://github.com/donmccaughey/C-evo-x) by Steffen Gerlach is in the public domain, as its readme and the `LICENSE` of this fork say (looked at at commit `8e2e203`). `Project/Protocol.pas` has it in tables: `AdvPreq` with what some 90 advances need, `Imp` with the cost of buildings and wonders, and `Terrain`. It is a descendant of *Civilization II*, though, and many names are the same, so do not copy the tree: choose some 20 discoveries, order them by the history of technology, and take the size of the numbers as a first guess for machine games to correct. Its pictures and sounds have many authors, so leave them.
    - **Texts: write them.** A sentence for each discovery is short. For quotations there are old books at Project Gutenberg, free in the USA: [Vitruvius](https://www.gutenberg.org/ebooks/20239) on building, [Agricola](https://www.gutenberg.org/ebooks/38015) on mines and metals, [Bacon](https://www.gutenberg.org/ebooks/45988) on science. Check the year of a translator's death for other countries. Facts and dates are free; [Wikidata](https://www.wikidata.org/wiki/Wikidata:Licensing) is CC0, but had a date for only 5 of 19 inventions that were tried.
    - **Not the Historical Tech Tree.** The code of [that project](https://github.com/etiennefd/hhr-tech-tree) is MIT, but its readme says of the data: all rights reserved.
    - **Other sources.** The rules of a game are free to use. [Freeciv](https://github.com/freeciv/freeciv) is under the GPL and [Unciv](https://github.com/yairm210/Unciv) under MPL 2.0: take no code, text or tables from them.
    - **Not a second `realms`.** What sets it apart is cities that build, the tree, units of many kinds, and a hires map with pictures. Settle first whether it is a program of its own or grows out of `realms`.
    - **In steps.** First the map, settlers, cities that grow and build, some 20 discoveries, a few units and one rival. Then more rivals, barbarians, buildings and wonders, and trade. The code has to be written anew for a 6502. The size of the program and the time of the machine's turn are the risks, so measure `realms` first.
3. **Mini-C for the 68000.** A second half of the compiler, `mcg68`, that makes 68000 assembly of the intermediate form of `mcc` ([ADR 0206](adr/0206-a-compiler-in-two-halves.md)), for `crates/compare` to run and to put beside that of `gcc`. The machine stays a 6502. [mcc-68000.md](mcc-68000.md) is the plan: sizes, registers, calls, library, assembler, and what each record of the form becomes.
    - **In steps.** First code that keeps every value on the stack and gives the right results for all benchmarks, then registers for the tree of an expression and for `register` variables, then the numbers in `docs/processors.md`.
    - **Settle first** whether the nodes of large expressions fit in memory, and whether an `int` really stays at 16 bits, which `gcc` needs `-mshort` for.
