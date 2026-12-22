# Design

## Context

See proposal.md for motivation. Constraints found in the code:

- `internal/computer/sound.go` holds one voice and reports `Tone(cycle, period)` to a sink. `internal/sound` renders it at amplitude 8192. The slot runs to `$08DF`, and `$08D4` up is unused.
- `TMRHALT` sleeps to the next tick and repaints but never takes a key. `k_frame()` (BRK) repaints and polls a key into `KEYLAT`.
- Interrupt handlers cannot be written in C (`docs/c.md`).
- Only the OS shell compiles C; `go65 file` takes assembly. A C source may include only files in the mounted root and the toolchain's headers (ADR 0083).

## Goals / Non-Goals

**Goals:** a second voice that leaves one-voice programs unchanged; one copy of the songs; music that keeps time while the lights change.

**Non-Goals:** volume, envelopes, other waveforms, a general music format, a kernal music routine, sprites, falling snow.

## Decisions

- **Voice 2 repeats voice 1's layout four bytes up.** `SNDCTL2` `$08D4`, `SNDPER2` `$08D6`/`$08D7` (`SNDPER2H` in assembly). Each voice has its own latch. A shared control register with a bit per voice would start both on the same cycle, but every note on one voice would then restart the other's wave.
- **The sink learns the voice.** `Tone(cycle, voice, period)`, voice 0 or 1. The renderer keeps a start cycle and period for each and adds their levels. Each voice stays at 8192, so the sum reaches 16384 and fits 16 bits, and one voice alone gives the same samples as today. Halving each voice to keep the peak was rejected because it would make existing programs quieter.
- **ADR 0115 records the voice.** It adds to ADR 0114, which stays Accepted. In hardware it is one more divider in the FPGA, mixed through a second resistor.
- **C with cc65, in `examples/bin`.** Like `clock.c`, so the shell runs them by name. There are no `make` targets, because `go65 file` takes no C. mcc is not a target, because `go65.h` is for cc65.
- **Shared code in `examples/bin/carols.h`.** Static data and functions, included by both programs. The shell compiles a single source file, so a second `.c` would not be linked.
- **Song format.** Each part is an array of note and length bytes: an index into a period table (chromatic, C3 to at least G5, 0 a rest) and a length in sixteenths, ended by a zero length. A song has a title, ticks per sixteenth, a melody and a harmony. Periods are `round(1023000 / Hz)`. The last 2 ticks of each note are silent so repeated notes are heard apart.
- **Polled ticks.** The timer runs at 17,050 cycles (60 Hz). Each pass sleeps on `TMRHALT`, acknowledges, advances both parts, advances the lights, calls `k_frame()` and tests `KEYLAT`. The player works out both voices' next periods before it stores either control register, so notes start together.
- **Blink by palette.** Each light group has its own palette slot, which `k_setpal` switches between bright and dim every 20 ticks, one step apart. Redrawing the lights would cost more and change the page. Scene colors use slots 16 and up, so the text colors survive.
- **Drawing.** The sky and snow are `mm_fill`s. Rows of the tiers, star, lights and presents are copied with `k_hline` from a filled line buffer, and the bows use `k_foval` (which fills a box, not an oval, so the lights do not use it). Everything is on hires page 1.
- **Songs are public domain.** All five melodies are traditional or 19th century. The harmony parts are written for this demo rather than copied from a modern arrangement, and a comment names each song's origin.
- **Tests read the machine.** Go tests build the programs with cc65 and run them with a sound sink, comparing the melody with note names written in the test. Pixels and palette slots are read from the banks.

## Risks / Trade-offs

- [cc65 code misses a tick when a note and a light change fall together] → Test that no pass takes more than one tick after the first frame.
- [Drawing takes long at 1 MHz before anything shows] → Test that the first frame comes within 5 seconds of cycles.
- [Tests cannot tell whether the harmony sounds good] → The user listens to a `-wav` recording before the tree is built.
- [Two square waves sound harsh in close intervals] → Keep the harmony mostly in thirds and sixths below the melody.
