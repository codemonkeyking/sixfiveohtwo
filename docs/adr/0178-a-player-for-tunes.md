# 178. A player for tunes, and abc notation

Date: 2026-12-27

## Status

Accepted

## Context

`carols.h` and `lunar.c` each had a player in C, with a table of periods, repeats and a sway of their own. A new note took `xmas` 5,000 to 12,000 cycles. The tunes of `lunar` came from abc notation and were turned into tables by hand.

## Decision

- **`<tune.h>` is a library in assembly**, `examples/src/lib/tune.asm`. A program pays only for it when it plays, and `.need` leaves out what it does not call ([ADR 0164](0164-programs-get-what-they-use.md)).
- **A table is pairs of a note and a length**, as both players had it. Notes now count from C1, so one numbering serves every program, and `shift` moves a voice.
- **Each voice counts units, and one counter the ticks of a unit.** There is no multiplication, and most ticks look only for a breath or a sway. The price is that all voices share a tempo and the shortest note.
- **Periods are one octave of words, shifted and rounded.** That is 24 bytes, and no note up to C7 is more than 0.3% off. Rejected: a table of all notes, 168 bytes, which saves about 100 cycles a note.
- **The program calls the player once a tick**, by `tune_tick`, `tune_run` or from an interrupt. It uses only `$C0`–`$D7`, which the handler of [ADR 0177](0177-assembly-and-interrupts-in-c-programs.md) keeps. Rejected: a player that takes the interrupt itself. `xmas` and `lunar` sleep on the timer, and drums or lights that follow the music would need a hook.
- **Drums stay in `lunar`.** One program has them.
- **`abc` is a program of the machine, in C.** It writes C or `asm` source, so tables are made once and committed, as the song file is. It counts lengths in 960ths of a whole note, which covers sixty-fourths, triplets and quintuplets without fractions.
- `make library` only packs the library, for work on it.

## Consequences

- `carols` opens and closes its pipes on the same ticks as before. The periods of some notes changed by one cycle, because they are rounded now.
- The first notes of a song have the level of all others. They were louder until the first rest.
- `songs.asm` keeps its hand-written parts, with the new numbers for the notes.
- Names that start with `TN` belong to the library now.
