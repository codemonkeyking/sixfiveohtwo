# 204. A game of nations

Date: 2026-12-29

## Status

Superseded by ADR 0209

## Context

The backlog asked for a game of nations like *Conquer* (Edward Barlow and Adam Bryant, 1987), for one person against realms of the machine. The source of *Conquer* is under the GPL 3 and this repository is under the MIT license. The machine has 1.023 MHz, a C compiler that keeps strings, data and resident code below `$7800` in a program with segments, and two banks that a program on the text page does not use.

## Decision

- **`realms` takes the idea and nothing else.** The source of *Conquer* was not opened. Name, rules, numbers, words and code are our own, and `NOTICE` names the game.
- **A sector is in two places.** A byte in main memory has terrain, owner and use, which loops over the map ask for. Eight bytes in bank 2 have people, soil and ore, with four to spare for forts and sieges. What the person knows is a second plane of the same bytes, as it was last seen, so what is remembered needs no code of its own.
- **Persons and the machine give the same orders** through the same functions, at the same prices. The machine does know the whole map. Fog for each realm would take a plane and a search for unknown land each, for little that a person would notice.
- **A mind has three parts**: the use of land, soldiers, and moves. An army scores the sectors near it by worth, enemies and distance, and steps towards the best. Rejected: a search over ways as in `rails`.
- **What is asked most is in assembly**: chance, distance, the search for armies, sight, and the look of map rows, in `fast.asm`, `near.asm` and `page.asm`. The C around them stays, and tests in C compare or pin both.
- **A town costs 500 gold for each town that a realm has.** With one price for all, realms either never saved for a town or drowned in gold.
- **A saved game is read again before it takes the place of the old one.** `fwrite` of mini-C always returns `n` and `fclose` 0, so a full disk shows only that way. The file has a mark with a version and a sum, and is read to its end before any of it is used.
- **Diplomacy and sieges come later**, in the bytes left free. Until then all are at war with all.

## Consequences

- With four realms of 16 armies and all land taken, a season takes 18.2 million cycles with its drawing, 17.7 seconds, and the limit of the spec is 20. The first version took over 25 million. In 36 games of the machine the worst season took 14.8 million without drawing. The slowest cursor key, which scrolls eight rows, takes 97,647 cycles of the 102,300 in a tenth of a second. Tests keep both.
- 36 games of the machine against itself: dwarves won 14, humans 9, elves 8, orcs 5. All went to season 100, with 6 to 177 battles, and in 13 of them one realm was gone. With an attack of 10/8 instead of 9/8, orcs had won 97 of 100.
- These games show that no people is far too strong. They do not show whether the game is fun.
- Whoever changes what is saved changes the mark, and older games are refused.
- `rails` trusts the result of `fwrite` and does not notice a full disk.
