# 182. rails is in segments, and a saved game is its memory

Date: 2026-12-27

## Status

Accepted

## Context

A saved game and the best results made `rails` 1.4 KB larger than main memory, which ends at `$BB00` for a program. More is planned for it.

## Decision

- **Parts of the program wait in the image file** (`#pragma paged`, [ADR 0131](0131-page-some-functions.md)): what a person sees, what computers do, the work of the engine with contracts and track, and what is there once a game with the files. What loops call stays in memory: the search, `apart()`, `makes()`, drawing. All of that, the strings and the data must end below `$7800`.
- **The track takes half the memory.** Since a piece has one owner ([ADR 0181](0181-track-has-one-owner.md)), four bits hold it, so directions 0 to 2 and those across from them share a byte. The search takes about ten cycles more for each neighbor that has no better way yet.
- **A saved game is a copy of the variables**, 3 KB in `/lib/rails/game`, after a mark. A program with other variables needs another mark, and then old files are refused. Rejected: a format of its own with conversions, for a game of an evening.
- **There is one saved game.** `q` offers to save. `rails` without arguments asks whether to go on, and a game that ends removes its file. The best four results of persons are in `/lib/rails/best`.
- **Tests of the game put their own code in a segment too**, or it would not fit.

## Consequences

- Each of the four segments has room for about 10 KB more; main memory has half a KB.
- Calls between the parts load a segment from the file, so none may be in a loop.
- Track no longer covers the names of cities, because the names are drawn again after it. A loaded game looks as it did.
