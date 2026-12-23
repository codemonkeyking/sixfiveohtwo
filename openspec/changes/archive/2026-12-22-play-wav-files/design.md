# Design

## Context

`internal/computer` holds the sound registers and tells a sink about each store at its cycle; `internal/sound` renders 352,800 integer steps a second from that (ADR 0121). A run that nobody hears has no renderer. The file device moves at most 256 bytes a command into main memory and adds no cycles (ADR 0099). The slot `$0940` is free. ROM has 1,248 free bytes, in holes; the two largest are 289 bytes at `$F69F` and 183 at `$E9C2`.

The user chose a queue in the device, PCM of 8 or 16 bits in mono or stereo, a fourth sound source with its own level, and a `play` command, C calls and kernal entries. The user also ruled out an earlier plan in which the program topped up the queue: a file must just play, without disturbing animations or timing.

## Goals / Non-Goals

**Goals:** files of any length that play after one call, cost the program no cycles, and give the same bytes on every recording.

**Non-Goals:**
- Rates above 44,100 Hz, 24-bit, floating-point, compressed or `WAVE_FORMAT_EXTENSIBLE` files. Convert them on the host.
- Stereo output, looping, seeking, or two files at once.
- Recording from a microphone.
- Sound that outlives its program. It stops at the prompt, as voices do, so `play` waits for the end.
- A sample in `xmas`, and bindings in the mini-C library.

## Decisions

**The device reads the file itself.** The program opens the file, reads the header and gives the handle to the sound device, which owns the file from then on and keeps its queue full. In hardware the bridge microcontroller, which serves the SD card and already runs the file device, sends the bytes to the FPGA's queue over the link they share, so the CPU and its bus take no part. Rejected: a program that tops up the queue, which ties sound to its frame rate; a ROM interrupt handler that does it, which takes the only timer and adds cycles to animations; and loading the whole file into a bank, which limits length and competes with the hires pages.

**Taking the file frees the handle.** A program keeps its four handles, and closing all of them does not cut the sound.

**The length is fixed at the start**, as the smaller of `SMPSIZE` and what is left of the file. `SMPBUSY` then depends only on cycles, not on when the host reads. The renderer reads the file as it goes, so a run that nobody hears reads nothing. If the file shrinks or fails while it plays, the rest is silent for its length.

**Blocks from main memory stay, for sounds a program makes itself.** One command copies a block into the queue, as the memory manager's commands do. Up to 8 KB then plays without attention. While a file plays the queue belongs to it and a block is refused.

**8 KB.** The queue holds 46 ms of the largest format, which covers a slow SD card read, and 0.74 s of 8-bit mono at 11,025 Hz.

| Offset | Register | |
|---|---|---|
| +0 | `SMPCTL` | `SMPRUN` 1, `SMP16` 2, `SMPSTER` 4; `SMPBUSY` `$80` reads 1 while samples are left |
| +1 | `SMPVOL` | 0 to 15 |
| +2/+3 | `SMPPER`/`SMPPERH` | cycles a sample, in 1/256 |
| +4/+5 | `SMPPTR`/`SMPPTRH` | block address |
| +6/+7 | `SMPLEN`/`SMPLENH` | block length |
| +8 | `SMPCMD` | `SMPPUT` 1, `SMPCLR` 2, `SMPFILE` 3; reads the result |
| +9/+A | `SMPLEFT`/`SMPLEFTH` | queued block bytes left; loading the low byte captures the high one, as `TMRCNT` does |
| +B | `SMPHND` | handle of the file to take over |
| +C–+F | `SMPSIZE` | bytes of the file to play |

**The period is in 1/256 cycle.** Periods in cycles are the device's unit, but 44,100 Hz is 23.2 cycles, and a whole number would be 15 cents off. With the fraction the error is under 0.02%. 16 bits reach down to 3,997 Hz, hence the lower limit of 4,000. The ROM divides 261,888,000 (1,023,000 × 256) by the file's rate with UDIV. With another `-hz` a file changes pitch, as notes do.

**One timeline, used twice.** A small type in `internal/sound` works out how many samples are gone at a cycle from the cycle the queue last started, the period and the format. The computer keeps one to answer `SMPLEFT` and `SMPBUSY` when nobody listens; the renderer keeps one beside the bytes. Both see the same stores at the same cycles, so they cannot disagree. A change of period, format or run bit, and a block after the queue ran out, start a new stretch. A cycle count that goes backward, as after a monitor command, counts as no time passed, as in the timer.

**The sink gains `Queue(cycle, block)`.** A file goes to it as a reader with its length. The other sample registers go through `Store`. Rejected: sending each byte as a store, which would hide the block's bounds and cost more.

**Straight lines between samples.** The renderer interpolates in integers, so an 8 kHz file is not harsh. The last sample before the queue runs out is held for its period and then the level is exactly 0, which the speaker needs to see silence. Rejected: holding each sample, which adds a buzz above the file's own range.

**Level 15 is the full output range.** A file then plays as loud as it was recorded, and `-wav` recordings keep their level. A voice is a quarter of that, so a sample beside music wants a level near 4; the docs say so. The existing limiter handles the rest. Rejected: a voice's level as the top, which makes every file quiet.

**`SNDFLT` bit 3 routes samples to the filter.** It is unused today and next to the bits of the three voices.

**The header is read in ROM.** WAVPLAY walks the chunks in `IOBUF`, so assembly, C and `play` share one parser, and hands the open handle to the device at the first data byte. Its entry table is at `$EA73`–`$EA78`, just below the sprite routines, with WAVSTOP and helpers under it and the parser in the hole at `$F69F`. The two holes hold 472 bytes, for at most 360. Rejected: parsing in each program, or in the host.

**`play` is assembly**, in `examples/bin`, like `sleep`. It starts the file, then sleeps on the timer and draws a BRK frame each tick to see a key, as `carols` does, until `SMPBUSY` clears. It takes the rest of the line as the path, so names with spaces work.

**UDIV is fixed on the way.** It lost the 17th bit of its remainder for divisors of `$8000` and up, which includes 44,100. The fix takes 2 of the 360 bytes.

## Risks / Trade-offs

- [The ROM code may not fit its two holes] → Write WAVPLAY first and measure. Smaller holes (142 bytes at `$FC1A`, 144 at `$D870`) can take a helper. The 360-byte limit stands; tell the user before going over.
- [Later backlog items need ROM too: error texts, prebuilt images] → About 890 bytes stay free, and the ADR records it.
- [The host reads a file while rendering, and a slow disk could stall a window run] → Read ahead in blocks of at least the queue's size; the speaker's 200 ms reserve covers the rest.
- [WAVPLAY uses `IOBUF`, which other syscalls use too] → Only until it returns. Documented: do not call it from an interrupt handler.
- [Full-scale samples and three voices clip] → Limited, not wrapped, and the docs give a level for music.
- [A wait in RDKEY stops cycles, so samples pause there] → As tones do today. Programs that look for a key each frame are not affected.
- [Hardware needs 8 KB more buffer and up to 176 KB a second from the bridge] → The queue shares the SRAM proposed for the room, and the bridge must read the card ahead and serve file commands in between. `docs/hardware.md` says so.
