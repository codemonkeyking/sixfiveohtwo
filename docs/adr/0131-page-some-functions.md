# 131. A pragma that pages some functions, and songs in a data file

Date: 2026-12-23

## Status

Accepted

## Context

`mcc -paged` ([ADR 0130](0130-segments-in-the-image-file.md)) puts every function in a segment. A program with a loop that has to keep up with the timer wants the opposite for most of its code: `xmas` runs its loop 60 times a second, and only its opening and its curtain are not needed all the time. It is also started by name, so the choice has to be in its source, not in an option of `cc`. And it held all twenty songs, 7 KB, to play one.

## Decision

- **`#pragma paged` and `#pragma resident`.** The functions after the first go into a new segment of the image file, and those after the second into main memory. `cpp` passes these two on and still drops the others; cc65 knows neither and keeps all in memory. Data stays in main memory in either case. The first of them has to come before the first function, because calls in what was already written could not reach a segment.
- **A plain `JSR` reaches what stays in memory.** `mcc` calls a function through `MCFAR` only when it is in another segment or not defined yet. That goes for `-overlay` too, and the library, which `mcc` knows by the header it comes from, no longer goes through `MCFAR`. A segment may call a resident function that calls another segment: `MCFAR` puts back the one that was in the window.
- **`xmas` pages its opening and its curtain.** What draws the scene is in two segments, and the curtain, for the start and the finale, in a third. Nothing in between is paged, so the show does not wait for the file.
- **The songs are in `/lib/carols/songs`,** made by `asm` from `songs.asm` beside it. `carols.h` reads a song when it starts, with seek and two to four reads. Both files are in the repository, and a test compares them. Rejected: macros for the phrases that repeat, as the C source had; `asm` holds 16 macros and does not look for one inside another.

## Consequences

- The part of `xmas` that stays in memory went from 37,290 to 19,351 bytes, with 12,040 in segments. Its pace is the same, 1,521 ticks for the first 1,500 frames where it was 1,520.
- The self-compiled `mcc` compiles `hello.c` in 8.1 million cycles, from 8.4, because its library calls are direct.
- `carols` and `xmas` need the song file. Without it `carols` says so, and `xmas` is silent.
- `mcc` says `run cpp first` for every directive it does not know, not only for those of `cpp`. That and a shorter reader for directives made room: its cc65 build has 146 bytes left.
- Paging does not make the opening faster. `xmas` is slow to start because `mcc`'s code takes 16 seconds to draw the scene behind the curtain. [ADR 0132](0132-xmas-loads-its-scene.md) ends that by loading the scene from a file, which also takes the drawing code out of the segments counted here.
