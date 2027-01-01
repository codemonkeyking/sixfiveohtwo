# Design

## Context

See proposal.md for why, and the spec for the rules. `realms` was measured first, on 2026-12-30:

| What | Measured |
|---|---|
| Main memory of `realms`, of the 28,160 bytes from `$0A00` to `$7800` | 17,444; 10,716 free |
| Its six segments in the image file | 594 to 7,094 bytes, of 16 KB each |
| Its season with four realms of 16 armies and all land taken | 18.2 million cycles, 17.7 s |

Probes for this game, in mini-C with `register` variables:

| What | Cycles |
|---|---|
| 220 pictures of 16×16 with `pic_put`, a map of 20×11 | 220,137, about 1,000 each |
| Moving the whole picture by a sector with `mm_move` | 955 |
| Three lines of text in a panel | 17,187 |
| The best 8 of the 21 sectors of a city | 85,045 |
| The worth of each of 2,300 sectors as a place for a city, with four neighbors | 2,800,710 |

So drawing is not a risk. What the machine thinks is, and only if it looks at the whole map in every turn.

Limits: what stays in memory ends below `$7800`, segments wait in the image file with `#pragma paged` ([ADR 0131](../../../docs/adr/0131-page-some-functions.md)), `mcc` holds 254 functions, 254 globals and 8 KiB of literals, and a call to another segment must not be in a loop.

## Goals / Non-Goals

**Goals:**
- Rules that tests call without a screen, keys or time, and that the person and the machine use through the same functions.
- Room in the records for more peoples, wonders, trade and boats.

**Non-Goals:**
- A common library with `realms`, levels of difficulty, sound, the mouse, and files of older versions.
- Choosing single sectors for a city by hand. The aim of a city does that.

## Decisions

- **A program of its own, named `ages`.** Cities, a tree and units of many kinds replace nearly all of the rules of `realms`, whose people live in sectors and whose armies are numbers. Its page is text; this one is hires. Both in one program would not fit. Rejected: growing out of `realms`.
- **Ideas of `realms` are copied, not shared**: the map by chance, the byte of a sector with a second plane for what is known, the generator of chance with its state in the game, orders that return a reason, and a saved game that is read again before it replaces the old one. A shared header would tie its saved games and tests to this one. Assembly such as `roll` and `apart` is copied and fitted.
- **Files.** `examples/lib/ages/`: `land.h` (map, sight), `rules.h` (cities, discoveries, units, the turn), `tables.h` (numbers and names), `minds.h` (the machine), `fast.asm` and `way.asm` (what is asked most, and the way around water), `pictures.asm` and the file `pictures` made from it, and `words` (the sentences and the help); `examples/bin/ages.c` has the screen, the keys and the files. Suites `ages_land_test.c`, `ages_rules_test.c` and `ages_minds_test.c` include only what they need.
- **Banks.** Page 1 in bank 2 is shown. Bank 3, page 2, is the store, because opaque pixels hide it: what the person knows, and the records of cities. Bank 1 has the pictures from `$4000` and the font of `<text.h>`.
- **A sector is a byte in main memory** (2,560 bytes): terrain in 3 bits, one for a rich sector, one for *worked*, one for *city*, one for *unit*, one free. The last two make most questions about neighbors one load. Who owns the city or unit comes from a search of the lists, in assembly.
- **A unit is 8 bytes** in main memory: sector, kind, people and guard, moves, health, goal. 64 take 512 bytes. **A city is 32 bytes**: sector, people, size, aim, food, work, what it builds, buildings (16 bits), worked sectors (a mask of 21 bits), gains of the turn, name, the rest free. 32 take 1 KB in main memory.
- **A city chooses its land again only when something changed**: size, aim, a discovery that changes land, or a unit or city nearby. Otherwise its gains are kept. In the worst case, all 32 cities, the probe says 2.7 million cycles.
- **The machine thinks locally.** Places for cities are scored once, when the map is made, into a plane in bank 3, and only the sectors around a new city are scored again. Settlers look at what is within eight sectors. Units look within five, as in `realms`, and step towards a goal around water.
- **A mind has four parts**: the next discovery (by what the cities lack: food, defense, work, knowledge, then the shortest way to steam), what each city builds (a defender first, settlers while there are places, buildings by need, then attackers), settlers, and soldiers (defend a city in danger, else gather and attack the nearest city if stronger).
- **No gold.** Land gives food, work and knowledge, and units are paid in work. Gold comes with trade in the next step.
- **No work on the land by settlers.** Discoveries raise what terrain gives. That leaves out a kind of order, pictures and a part of the mind.
- **The tree is our own**, in the order of the history of technology:

  | Discovery | Needs | Gives |
  |---|---|---|
  | Archery | – | archers |
  | Farming | – | grass +1 food |
  | Herding | – | plain +1 food |
  | Masonry | – | walls |
  | Pottery | Farming | granary |
  | Sails | Herding | water +1 food |
  | Wheel | Herding, Pottery | chariots |
  | Bronze | Pottery | spearmen |
  | Writing | Pottery | library |
  | Iron | Bronze | swordsmen |
  | Geometry | Writing, Masonry | catapults |
  | Aqueducts | Geometry | aqueduct |
  | Water mill | Iron, Geometry | mill |
  | Paper | Writing, Water mill | city sector +2 knowledge |
  | Printing | Paper | city sector +3 knowledge |
  | Stirrup | Wheel, Iron | knights |
  | Gunpowder | Paper, Stirrup | musketeers |
  | Compass | Sails, Iron | water +1 knowledge |
  | Lenses | Printing, Compass | sight of three sectors |
  | Steam engine | Water mill, Lenses, Gunpowder | the game |

  The order is checked against dates in a public source when the sentences are written (task 3.3), and the ADR names it. The 20 sentences are ours.
- **First numbers.** Terrain begins from `Terrain` in `Project/Protocol.pas` of C-evo at commit `8e2e203`: food 3, 1, 0, 1, 1, 0 and work 0, 1, 1, 2, 0, 1 for grass, plain, desert, forest, hills and mountains, and moves 1, 1, 1, 2, 2, 3. Our changes: hills give 2 work, as nobody mines them here, water gives 1 food and 2 knowledge, and a rich sector 2 more of what it gives most. A discovery costs `d × (5d + 15)` knowledge, where `d` is its place in the table. Games of the machine corrected the numbers from a first guess of 10 × the place, with which steam came in turn 76.

  | Unit | Attack | Defense | Moves | Work |
  |---|---|---|---|---|
  | Settlers | 0 | 1 | 1 | 20 |
  | Warriors | 1 | 1 | 1 | 10 |
  | Archers | 2 | 2 | 1 | 20 |
  | Spearmen | 1 | 3 | 1 | 20 |
  | Chariots | 3 | 1 | 2 | 30 |
  | Swordsmen | 4 | 2 | 1 | 30 |
  | Catapults | 6 | 1 | 1 | 40 |
  | Knights | 5 | 3 | 2 | 50 |
  | Musketeers | 4 | 5 | 1 | 50 |

- **Sources, and what they allow** (looked at on 2026-12-29):
  - [OpenCiv](https://github.com/RyanGrieb/OpenCiv) at `9ec3fa7`: code MIT, pictures in `client/assets/` CC BY 4.0. How it divides the problem may be read. Its tables in `server/config/` follow Civilization V and must not be used. *Civilization* is a trademark of Take-Two: neither it nor "Civ" is in the name.
  - [C-evo](https://github.com/donmccaughey/C-evo-x) at `8e2e203`: public domain, for the size of numbers only. Its tree is close to that of *Civilization II*, and its pictures and sounds have many authors, so neither is used.
  - Quotations, if any: [Vitruvius](https://www.gutenberg.org/ebooks/20239), [Agricola](https://www.gutenberg.org/ebooks/38015) and [Bacon](https://www.gutenberg.org/ebooks/45988) at Project Gutenberg, free in the USA; check the year of a translator's death for other countries. Dates are free, and [Wikidata](https://www.wikidata.org/wiki/Wikidata:Licensing) is CC0 but had few of them.
  - Not used at all: Freeciv (GPL), Unciv (MPL 2.0), and the data of the Historical Tech Tree (all rights reserved).
- **A battle in rounds.** Both have up to 10 health. In each round one of them loses 2, with a chance by attack against defense × ground, until one has none. What the question before an attack says comes from the same two numbers.
- **The screen** is 20×10 sectors, 160 rows, and a panel of five lines. A sector is drawn from its terrain, then a city or unit over it, with the mark of its people and small digits, all within its 16×16 pixels. So scrolling is one `mm_move` and a new column or row of pictures. The tree, the list of what to build and the help use the whole page, and the map is drawn again after them.
- **Pictures are drawn for this game**, 21 with 16 colors, as text in `pictures.asm`; a test compares the file with its source, as for the songs of `carols`. Rejected: those of OpenCiv, although CC BY 4.0 allows it. They have four times the pixels and more colors, so they would have to be drawn again anyway, and each would need a check that it does not look like one of Civilization V.
- **Keys**: `h j k l` and `y u b n` or the arrows move the cursor, or the unit that is taken with `m`; `w` next unit, `s` skip, `g` guard, `B` found a city, Return opens a city, `T` the tree, `E` ends the turn, `?` help, `:` commands. Small letters move, capital ones order, as in `realms`.
- **A saved game** is a mark with a version, the variables as one `struct`, the plane, what is known, and a sum, in `/lib/ages/game`, written to `/lib/ages/new` and renamed.
- **Segments**: the map by chance; founding and taking a city; a battle; the turn of cities and discoveries; the minds; the map with its keys; start and files; pages of cities, tree, help and the turn. Moves and what a city works stay in memory, as the minds call them in loops.

## Risks / Trade-offs

- [The rival takes longer than 10 seconds] → task 4.3 measures a full world before there is a screen. Then the choice of land goes to assembly, as did the loops of `realms`.
- [Main memory, 254 functions or 8 KiB of literals run out, with two libraries more than `realms`] → `segs` of the image are read after each group. The sentences and the help can go to a file, and small functions become macros.
- [One people always wins, or nobody reaches steam] → 20 games of the machine are counted by winner, kind of end and length, and numbers changed until all three ends occur or the ADR says why not. Whether it is fun, only a person can say (task 7.2).
- [The rival knows the map] → accepted as in `realms`, and said in the documentation.
- [Small pictures are hard to tell apart] → task 5.1 looks at them on a screenshot, also in gray, before the screen is built on them.
