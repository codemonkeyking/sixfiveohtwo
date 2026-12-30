# Design

## Context

See proposal.md for why, and the spec for the rules and keys. What shapes the approach:

- 1.023 MHz and `mcc`. `register` variables and bytes make loops several times faster ([ADR 0203](../../../docs/adr/0203-faster-code-from-mini-c.md)).
- A program with segments must end what stays in memory (library, strings, data, resident code) below `$7800`, about 27 KB. Segments of up to 20 KB wait in the image file with `#pragma paged` ([ADR 0131](../../../docs/adr/0131-page-some-functions.md)). A call between segments loads one, so none may be in a loop. `mcc` holds 254 functions, with those of the headers.
- A program on the text page does not draw in banks 2 and 3, and paged segments do not use them, so both are free here.
- `rails` has the same shape: a saved game that is a copy of its variables, and tests that include the game ([ADR 0182](../../../docs/adr/0182-rails-in-segments-and-saved-games.md)).

## Goals / Non-Goals

**Goals:**
- Rules that tests call without a page, keys or time, and that persons and the machine use through the same functions.
- Room for diplomacy and sieges, in the sector and in the program, without a new design.

**Non-Goals:**
- Balance between the four peoples beyond what a run of machine games shows.
- Levels of difficulty, and a memory of what a rival did.
- Files of older versions.

## Decisions

- **The name is `realms`.** Its peoples are the usual ones of fantasy; all else is ours. The source of *Conquer* is not opened while this is written. Its ideas are known from the backlog item, and that is all we take.
- **Files.** `examples/lib/realms/land.h` (sectors, map by chance, sight), `rules.h` (orders, battles, the season), `minds.h` (the machine's realms), and `examples/bin/realms.c` with the page, the keys and the files. Three suites include only what they need: `realms_land_test.c`, `realms_rules_test.c` and `realms_minds_test.c`, as one with all would not fit.
- **A sector is in two places.** One byte in main memory (2,560 bytes) has what loops ask most: terrain in 3 bits, owner in 3 and use in 2. Eight bytes in bank 2, `$0000`–`$4FFF`, have the rest: people (16 bits), soil, ore, and four spare for forts and sieges. What the person knows is a plane of the same bytes at `$5000`, as last seen. Rejected: all in the bank, where each look at a neighbor is a call; and all in main memory, which takes 20 KB of 27.
- **Loops over the map take a row at a time**: `mm_fetch` of 512 bytes, work through a `register` pointer, `mm_stash`. Growth into neighbors keeps three rows at hand, and writes a row back when nobody can come into it any more.
- **An army is 8 bytes**: sector, soldiers and goal (16 bits each), moves, and when it came. Four realms of 16 take 512 bytes. There is one army of a realm in a sector, so entering is joining. Which army is in a sector is found by a search of the list, in assembly.
- **The map by chance**: random heights on a coarse grid, blended between its points, less a slope towards the edges; the height gives water, plain, hills and mountains, and a second grid gives forest. A flood fill finds the largest land. It must have 1,000 sectors or more and four places 14 apart, or the next attempt begins. The place of a town gets good soil and hills nearby, so no realm begins without food or ore. Rejected: a map drawn by hand, the same each time.
- **Own chance.** A 16-bit generator in `land.h`, whose state is part of the game, so that a saved game goes on the same and a test sets its seed. The kernal's `k_rnd` shares its seed with whoever else calls it. The start takes the seed from the clock.
- **Orders are functions that answer with a reason**: `order_use`, `order_raise` and `order_move`, which also splits, return 0 or the number of a message, and change nothing unless 0. Keys and minds call the same ones, so the machine cannot cheat in what it does. It does know the whole map; the ADR and the docs say so. Fog for each rival would take a bit plane and a search for unknown land each, for little that a person would notice.
- **The order of a season**: the machine's realms move, in an order that turns by one each season; battles; land; food and gold; growth, hunger and debt; realms that are gone. The person has moved before them, which is a small advantage, and is accepted.
- **The forecast is the settlement**: one function computes the change of food and gold, and the end of the season applies its result. A key that changes something calls it again only for the sector that changed, by keeping the sums of the realm up to date.
- **A battle in rounds.** Strength is soldiers × people × ground, in eighths. In each round both lose a share by the strength of the other and a chance of ±50%, until one has lost half of its soldiers or is outnumbered three to one, and breaks. With three realms in a sector, the defender fights the others in turn, in the order of their arrival. Numbers are below 65,536 by a limit of 9,999 soldiers in an army; products go through `k_umul`.
- **First numbers**, to be corrected by machine games (task 4.4) before the page fixes them in texts:

  | | Plain | Forest | Hills | Mountains |
  |---|---|---|---|---|
  | Moves of 6 | 1 | 2 | 2 | 3 |
  | Defense, of 8 | 8 | 10 | 11 | 12 |
  | People at most | 500 | 200 | 200 | 50 |

  A town holds 2,000 and defends with 12. Farm 50 gold, mine 100, a town 500 for each town the realm has, a soldier 2 and then 1 each season. People grow by 1/16 a season, humans by 1/32 more. Orcs attack with 9/8. ADR 0204 has what the machine games changed.

- **A mind has three parts**, each in few loops. *Use*: when the forecast of food is short, the best soil becomes a farm; when gold is short, the best ore a mine; else a town if rich. *Raise*: as many soldiers as the forecast can pay, in the town nearest to danger. *Move*: each army looks at the sectors within five of it, scores each by worth (free land, soil, ore, a town), by the strength of enemies near it, and by distance, with a high worth for an own town in danger, and steps towards the best. Two armies do not get the same goal. Rejected: a search over ways as in `rails`, as steps towards a goal with a detour around water are enough for five sectors.
- **The page** is 64 columns of map, a line, and 15 of panel; 22 rows of map and two for messages and the `:` line. So the map scrolls only up and down. Each view has a sign for each kind and the background color of the owner. A redraw writes a row of glyphs and a row of colors to bank 1 at once with `mm_stash`; the cursor changes only two cells and the panel.
- **Capital letters are orders** (`F`, `M`, `T`, `R` raise, `E`, `V`) and small ones move, as `vi` has motions in small letters. `m` takes an army, `s` splits it, Esc or Return lets go.
- **A saved game** is a mark with a version, the variables of the game as one `struct`, the plane and the bank, and a sum of all bytes: about 24 KB in `/lib/realms/game`. It is written to `/lib/realms/new` and renamed after a good close, so a failure keeps the old one. A file is checked to its end before any of it is used, by reading it once without keeping it. The new file is checked the same way before it is renamed, as `fwrite` does not tell of a full disk.
- **Segments**: start, map by chance and files in one; minds in one; the settlement of a season in one; what is asked and shown rarely (help, points, messages) in one. The page and the keys are in one too, so that a key loads none. The orders and the row functions stay in memory.

## Risks / Trade-offs

- [The minds take longer than 20 seconds] → task 4.3 measures a full world before there is a page. Then the scoring of sectors moves to assembly, as in `rails`, or armies far from any enemy keep their goal for several seasons.
- [Main memory or the 254 functions run out] → sizes are read after each group. Strings can go to a file, and small functions become macros.
- [A dull game: rivals too weak, or one always wins] → 20 games of the machine alone are counted by winner and length, and the numbers changed until no people wins more than half. Whether it is fun, only a person can say (task 7.2).
- [Changing numbers breaks tests] → tests use the names of the numbers, not their values, except where the spec has them.
- [All at war with all until the next step] → accepted; the rivals fight each other too, which gives a person time.
