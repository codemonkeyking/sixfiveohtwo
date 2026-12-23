# 116. Block copies, rectangles and block printing

Date: 2026-12-22

## Status

Accepted

## Context

CHROUT stashes one glyph and one color at a time, so a 74-character line cost about 22,000 cycles, and COUT, WRAP, the shell and C all printed through it. HCHAR drew each of its 64 pixels with HPLOT. The memory manager ([ADR 0067](0067-aux-video-banks.md), [ADR 0069](0069-bitmap-copy.md)) can move such data in blocks at no cycle cost, but nothing copied or cleared main memory, and a picture narrower than the page needed one copy for each row and could not have a see-through color. The kernal jump table at `$FFB0`–`$FFF8` is full, and so is the memory manager's slot, but for four bytes.

## Decision

- **Four memory-manager commands.** 5 moves main memory (overlap-safe) and 6 fills it; both ignore the bank registers and drop bytes aimed at the I/O page or ROM. 7 copies a rectangle of `MMROWS` rows of `MMLEN` bytes, adding a stride to each side's offset after a row. 8 does the same and leaves out bytes equal to `MMKEY`. For 7 and 8, `MMBANK` 0 is main memory, so a picture in a program needs no stash; the destination must be bank 1–3. Commands 0–4 are unchanged and still refuse bank 0. Clipping is the caller's work.
- **Their registers take the free I/O slot `$0860`:** `MMROWS` `$0860`, `MMSSTR` `$0861`, `MMDSTR` `$0863`, `MMKEY` `$0865`. Giving old registers a second meaning would have fitted them into `$0880`–`$088F`, at the cost of clarity.
- **Kernal entries, not syscalls.** Printing and copying need no mounted root. A second kernal jump table starts at `$E400`: PRINT `$E400`, PRINTN `$E403`, MCOPY `$E406`, MFILL `$E409`. The routines follow it, within `$E400`–`$E7FF`.
- **NUL-terminated strings, with a counted form for buffers.** Printing has to look for control characters anyway. They and NUL are all below `$0E`, so one compare finds either, and a length in front of each string would save nothing. PRINTN takes a length in `$14`/`$15` for buffers such as C's `write()`.
- **PRINT is a COUT loop, in runs.** Characters up to the next control character or the edge of the row go out with one stash and one fill; control characters go through COUT; redirected output goes to the port a byte at a time. The one difference is that `$0A` starts a new line, as in WRAP.
- **CHROUT, WRAP and HCHAR keep their results.** CHROUT finds its row in a table, WRAP writes a word as a run, and HCHAR draws each font row as a one-row rectangle. Tests hold hashes of pages recorded from the old routines.
- The shell, `echo`, C `write()` and mini-C `puts` print through the new entries. The terminal session, which mirrors the characters that programs pass to COUT and CHROUT, mirrors these entries too.
- The C wrappers are in their own library files (`print.s`, `block.s`), because every program that uses one `kernal.s` wrapper links them all, and `mcc` has no bytes to spare.

Measured cycles:

| Work | Before | After |
|---|---|---|
| CHROUT, one character | 251 | 132 |
| 74-character line, PRINT in place of a COUT loop | 21,994 | 1,558 |
| Same line, WRAP | 29,151 | 7,709 |
| Same line, C `write()` | 41,409 | 2,179 |
| HCHAR, clear pixels skipped | 9,526 | 2,578 |
| HCHAR, clear pixels painted | 18,634 | 2,582 |
| A pass of `xmas` that moves the train | 4,168 | 1,126 |
| A frame of `orbits` | 112,239 | 109,387 |
| A frame of `life` | 349,929 | 344,015 |

## Consequences

- Programs that call CHROUT, WRAP or HCHAR are faster unchanged. Any that pace themselves by them run faster too; `orbits` gained 2.5%, which brings a year closer to its minute.
- PRINT and PRINTN find the text through the CPU but copy it from main memory, so text at `$2000`–`$9FFF` prints wrong while RAMRD is on.
- Free ROM falls by 471 bytes, from 4,071 to 3,600.
- The simulator does not charge for the bytes moved. Hardware would stall for them ([hardware.md](../hardware.md)).
- Sprites and filled shapes can be built on the rectangle commands.
