# Design

## Context

See proposal.md for why, and the spec for the rules. The state of the game is in [ADR 0208](../../../docs/adr/0208-four-peoples-battles-and-roads.md). These decisions were made with those of the change `discoveries-game-more`, before its four groups were built, and the person who plays has seen them.

1,480 bytes are free below `$7800`, and the end of a turn in a full world takes about 8.4 of the 10.23 million cycles that are allowed. At most four `.asm` files and 254 functions go into a program of `mcc`; all four files are used.

## Goals / Non-Goals

**Goals:**
- Sails have a use that one can see.
- Each group of tasks ends with a game that can be played, tested and committed.

**Non-Goals:**
- Routes along a path: a route is two cities and a distance.
- Peace, treaties and trade with rivals, and attacks of the rivals over the sea.

## Decisions

- **More to build, 27 items.** The list gets two pages, units and buildings, then wonders, each with letters from `a`. First numbers, which games of the machine correct:

  | Item | Needs | Work | Does |
  |---|---|---|---|
  | Scouts | nothing | 10 | 0:1, two moves, all land costs one |
  | Traders | Writing | 30 | 0:1, one move; a route |
  | Galley | Sails | 30 | 1:1, three moves, carries 2 |
  | Ship | Compass | 50 | 3:3, five moves, carries 4 |
  | Market | Writing | 50 | see the spec |
  | Harbor | Sails | 50 | see the spec |
  | School | Printing | 90 | see the spec |
  | Stone circle | Masonry | 90 | a knowledge more in each city |
  | Lighthouse | Sails | 100 | boats move two farther |
  | House of scribes | Writing | 120 | a gold more in each city |
  | Water gardens | Aqueducts | 150 | a food more in each city |
  | Great forge | Iron | 150 | a work more in each city |
  | Observatory | Lenses | 200 | two knowledge more in each city |

  The names are kinds of buildings that many peoples had, and the effects are ours, not those of another game. Who has which wonder is six bytes, the city of each.
- **Gold does not change what was balanced.** Units still cost work, and no aim asks for gold. So it adds a choice, and the machine needs few rules for it: a city in danger buys its defender, else the treasury buys the dearest building that it can pay. Rejected: upkeep in gold, which would change every number at once.
- **A city knows its traders.** Its record has the number of the unit, one at a time, and then the other end of its route. So `goal` stays free for where they go. Those of the machine go to its farthest own city that can be reached.
- **Who is on a water sector with a boat is aboard.** No list of cargo is needed. A boat takes along what is in its sector on water, and nothing when it leaves a city. So units board on the water, never in port, which leaves no doubt who goes with it. The boat defends its sector, and is disbanded only when nothing else is left.
- **Rivals at sea** use one boat at a time. Islands are no longer worth nothing as places, so `forget_islands` marks them instead, and a search of a quarter of the map in each turn finds one. The boat is built, settlers board, and the search for a way around water gets a second form for a way on water.
- **First make room.** What only segments call goes into segments, as before, until at least 3 KB are free.

## Risks / Trade-offs

- [Main memory runs out] → its size is read after each group, and work stops to make room below 1 KB.
- [A turn takes more than 10 seconds] → a rival plans only half of its cities in each turn, then `soldiers_at` in assembly. Fewer rivals change the spec and need the person's word.
- [Rivals grow too fast] → most have all 12 cities and 24 units by about turn 60, and the person called them quite prolific. 24 whole games are counted by winner, kind of end and length, and the numbers corrected.
- [Support and veterans make a strong people stronger still] → the same games count how often who leads in turn 60 wins; then support or the bonus gets smaller.
