# Design

## Context

See proposal.md for why, and the spec for the rules. The first step is [ADR 0207](../../../docs/adr/0207-a-game-of-cities-and-discoveries.md). A person played more than 50 turns of it; what they said is in the proposal. In 12 games of the machine with the places 21 to 53 sectors apart, no people had seen the other in the first 51 turns.

Measured on 2026-12-31 with copies of the program, in the world of the tests with two peoples of 16 cities and 32 units:

| What | Cycles |
|---|---|
| One rival thinks | 3.14 million |
| The end of the turn for both, with all 32 cities choosing their land again | 2.73 million |
| of that, one city chooses its land | 79,600 |
| One people's table of what sectors give, made anew | 215,700 |

Three rivals of that size would take about 9.4 million cycles to think and 5.5 to settle, of the 10.23 million that are allowed.

Memory: 538 bytes are free below `$7800`. About 4 KB of what stays there is text in quotes and tables, and more than 2 KB is code that only segments call, such as `count_yields`, `learn`, `begin_turn`, `next_unit` and `odds` (both counted roughly from the assembly). Segments wait in the image file, and there is room for 18 more.

Places for four peoples, tried on 20 maps: 16 sectors apart they were found on all 20, within 1,534 tries; 18 apart on 11 and 20 apart on 13, within 3,000.

The slowest keys take 95,380 and 101,334 of 102,300 cycles, for about 30 sectors. A picture takes 1,000 cycles, so two thirds of that is C around it, and a second picture for a road does not fit before that is faster.

## Goals / Non-Goals

**Goals:**
- Each group of tasks ends with a game that can be played, tested and committed.
- One set of rules for all peoples, as before.

**Non-Goals:**
- Reading games of the first version.
- Boats, more buildings, wonders, gold from cities and trade: the change `discoveries-game-boats-and-trade`.

## Decisions

- **Four peoples with 12 cities and 24 units each.** The world then has 48 cities and 96 units, against 32 and 64 now. Rejected: 16 and 32 for each, which takes about 15 million cycles; and two rivals, which is the way back if the time does not suffice.
- **Places in the lists.** Units keep 32 places for each people, so `FIRST` and `PEOPLE_OF` stay shifts, and barbarians get eight behind them: 1,088 bytes, 576 more than now. Cities have 48 records of 32 bytes, 512 more. Roads take 320. The 256 bytes that the caps leave unused buy speed.
- **First make room, then build.** Names go to bank 3, read from the file `names` at the start; rules that no loop calls across segments go into segments. At least 3 KB must be free before anything is added. Bank 3 is used up to `$2A00` by the game, and free from there to `$F9FF`.
- **Another people is anyone else.** `1 - who` and `2 - who` go. As a sector never holds units of two peoples, its first unit says whose it is.
- **What sectors give is one table**, of the people whose turn it is: 224 bytes now for two peoples, then 32 kinds of sector (terrain, rich, worked on) × 7 for one. Each people's table is kept in bank 3 and fetched when the people changes, and made anew only after a discovery.
- **Choosing land goes to assembly.** 48 cities would take 3.8 million cycles in C. A third of that is the aim. Estimated worst case: 3 × 2.5 million to think, 1.3 to choose, 0.5 for the rest, so 9.3 million. If it is more, a rival plans only half of its cities in each turn, as a plan changes little from turn to turn.
- **Meeting early.** Four places 16 apart instead of two 20 or more apart, scouts from the start, guards inland, and an army that leaves with two soldiers instead of four while no city is in danger. Scouts of the machine go to the nearest place of another people, then around it. Rejected: a smaller map, which leaves no room for 48 cities.
- **A machine that has soldiers to spare.** With scouts and nearer homes alone, only 7 of 20 games had a battle by turn 30. Its cities of size 3 and more now work instead of gathering food that they cannot use, free soldiers hunt the barbarian nearest to the capital, and barbarians on guard do not count as a danger, as they never leave. That makes 16 of 20.
- **Battles keep their rounds.** One function, `strength`, gives attack and defense with kind, ground, walls, support and experience, for the battle, the word for the chances and the machine, so that they cannot differ. Its numbers outgrow a byte: the sums are 16 bits. The battle calls back after each round only when the person attacks, and waits up to 12 frames there. Attacks of the machine are told in the news as before, so they cost no time in its turn. A veteran is a bit of the state. Rejected: units that shoot from afar, which need a target, a key and a mind of their own.
- **Moves are counted in thirds**, so that a road costs 1, and grass 3. The panel shows whole moves and thirds.
- **Roads are a plane of bits** in main memory, as a sector's byte has no room, and every step of every unit asks for it. They are not kept as last seen: on known land the person sees new roads of others too. 16 pictures, by which of the four straight neighbors have a road or a city, lie over the land, and 15 more for the corners. A corner is joined only when neither sector between the two has a road, so that roads side by side do not become a net of crosses.
- **The map is drawn in assembly**, a row at a time, before roads are added. Its aim is 2,000 cycles for a sector with one picture, which leaves room for a road in each.
- **Going far** uses the search for a way that the machine has, one step at a time, and the field `goal`, which units of the person do not use. It looks only at land that the person knows, on a copy of the map. When roads and cities lead all the way, it takes the shortest way along them, else the one with the fewest steps. Steps straight ahead are tried first, as they are as short as any, and only when water is in the way does it search the map. Rejected: weighing roads against steps, which needs a longer search and more memory.
- **Rest is an order.** Units that did not move always got two health back, but the game did not say so, and the person who played did not notice. Now `r` lets a unit rest until it is healthy or somebody comes, the panel says so, and a city gives four instead of two.
- **The machine's settlers work when no place for a city is left.** They walk from one of its cities to another, and make a road or improve land that a city works wherever they stand. A people with three cities and no settlers builds some for that, one with eight keeps two, and soldiers leave two of the 24 places free for them. The wheel comes earlier in what it learns. Without the last three there were 0 to 11 sectors of road in the world by turn 100, and now there are 49 to 62 in four games.
- **Fields and mines are the last free bit of a sector.** Terrain says which of the two it is. The search for a way marked land with it, so that works on the map while the real one waits in bank 3, which costs no more than clearing the marks did. Three bits of a unit's state say what it is busy with: fields or a mine with 1 to 4 turns left, a road with 1 or 2, or rest. A sector with them has a terrain picture of its own, so the map still draws one picture for it.
- **Five marks without more drawing.** A mark has four parts with a palette entry each, and every people's palette row makes a pattern of bright and dark of its own. Pictures: 10 and 5 for the land, 31 for roads, 15 for each of four peoples, 4 for the kinds that barbarians have, all of the 110 for which there is room. The text colors move behind the six palette rows. The byte of a known city holds its size in 5 bits and its people in 3.
- **Barbarians have no mind of their own**: `lead_soldier` with the nearest city as the target, and those on guard only strike who is beside them. They are warriors and archers, then swordsmen from turn 60, and knights from turn 100.
- **A saved game** gets the mark `AG3`, and the new lists, the treasury, the roads and what sectors give are in it or made again from it.
- **A smaller header.** `mcc` takes 254 functions in a program, and `six.h` declares 55, of which the game uses 12. `<sixpage.h>` declares those, with the same code behind it, as `<sixsys.h>` does for the tools.

## Risks / Trade-offs

- [A turn takes more than 10 seconds] → measured after the peoples (task 2.5) and after roads. In this order: half of the plans, `soldiers_at` in assembly, two rivals. The last changes the spec and needs the person's word.
- [Keys become slower with more units in the lists] → the search for the unit in a sector begins with its own people where that is known; the map is drawn in assembly, and task 2.4 measures both keys before roads are added.
- [Support and veterans make a strong people stronger still] → 24 whole games in the next change count how often who leads in turn 60 wins; then support or the bonus gets smaller.
- [Settlers of the person have too much to do by hand] → going far takes the steps, and the next unit passes over those at work. Building a road by itself along a way stays for later.
- [Main memory runs out] → its size is read after each group, and work stops to make room below 1 KB.
- [Three rivals at war with each other are too weak, or one always wins] → 24 whole games in the next change, as boats and gold change the numbers again.
- [It still is not exciting] → a person plays after group 3, before the rest is built, and the plan changes with what they say.
- [The change is large] → split after group 4; the rest is a change of its own.
