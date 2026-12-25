# 147. Santa rides the last train

Date: 2026-12-25

## Status

Accepted

## Context

For the last song of `xmas`, the train is to have a mail car, a passenger car with Santa and a stock car with his reindeer in place of the three flatcars with presents, and Santa is not to fly meanwhile. The cars have to change unseen. A round of the train takes 20.4 seconds and the shortest song 19.2, so a change at the first round of the last song could come too late to be seen at all.

## Decision

- **`scene.c` draws the cars and adds them to the scene file** ([ADR 0132](0132-xmas-loads-its-scene.md)) as three pictures of 46×33 pixels, 4,554 bytes. In `xmas` they wait at `$FA00` of banks 2 and 3, behind the hires pages, and at `$7200` of bank 1. Three rectangle copies put them into the train's picture on page 2.
- **They change as the train starts a new round, once the next-to-last song has less than 542 ticks (9 seconds) left.** Any round that starts earlier is followed by another at least 10 seconds before the end of the last song, whichever song that is.
- **The length of the next-to-last song is added up from its notes,** one a tick after it has started. All of them at once took longer than a tick.
- **No flight of Santa starts with less than 1,000 ticks left,** and one takes 450 at most, so it is over when the cars change.
- **The caboose stays**, and the length of the train with it. Santa's train comes round until the curtain falls.

Rejected: a longer show, since the train would drive in silence after the last song; and a table of the songs' lengths, which would have to be kept in step with them.

## Consequences

- In 320 orders of the songs, the whole of the last train was on the page 2 seconds or more before the end of the last song. With a short last song it comes in while the song before it ends.
- The pictures cost no main memory. The free ends of banks 2 and 3 that [the memory review](../review/memory.md) lists are in use while `xmas` runs.
- `./lib/xmas/scene.c` has to run after a change of the cars, as for the rest of the scene.
