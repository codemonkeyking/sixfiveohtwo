# 195. A game of falling blocks with a look of its own

Date: 2026-12-28

## Status

Accepted

## Context

The owner asked for a game of falling blocks in text mode, like the many for Unix terminals of the early 1990s, with a name, look and code of its own. The rules of such a game are free, but in the United States the look of a known one is not: in *Tetris Holding v. Xio Interactive* (863 F. Supp. 2d 394, D.N.J. 2012) a court [found](https://en.wikipedia.org/wiki/Tetris_Holding,_LLC_v._Xio_Interactive,_Inc.) that a copy had taken protected expression. Among what it named, all taken together, were a field of 20 by 10, the shadow where a piece will land, the next piece, blocks that change color when they land, rows of junk at the start, and a field that fills up at the end.

## Decision

- **`quarry`: cut stones fall into a pit 12 wide and 20 deep.** Kinds differ by their characters first, on colors of stone, copper and brick. There is no shadow, no change of color, no junk and no filling at the end. The next stone is shown, because the owner asked for it. This is caution and not legal advice.
- **A block takes two columns**, as a text cell is about twice as tall as wide.
- **A turn of the loop is one jiffy**: a frame, a key, and a wait. The fall counts these turns, so a key acts at once at every level. Rejected: waiting for the whole interval, as `snake` does, where only one key counts for each step. Rejected: the interval timer, for a difference that nobody sees.
- **The pit has walls in its array**, so one look at four bytes decides every move, turn and landing, without comparing columns and rows.
- **Rules only change variables, and come before all that draws.** `examples/test/quarry_test.c` includes the program and calls them.
- **The best eight scores are in `/lib/quarry.best`**, not in a directory of their own, as `fopen` makes none and git keeps no empty one. The file begins with a mark. One with another mark, too many scores or an end that is missing is an empty list.
- `snake` stays as simple as it is ([ADR 0148](0148-refreshed-examples.md)), and shares no code with it.

## Consequences

- With its drawing, a row takes less than 6 jiffies at the last level, where 3 are waited. A test keeps it so.
- Whoever changes the structs of the scores changes the mark, and old lists are lost.
- A terminal sends no release of a key, so a held Down goes on into the next stone.
