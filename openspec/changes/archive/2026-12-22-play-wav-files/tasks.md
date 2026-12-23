# Tasks

Write each task's test first and see it fail for the expected reason. Tests make their own `.wav` files. Run the full gates in group 5 only.

## 1. Sample channel

- [x] 1.1 Test the queue's timeline in `internal/sound`: bytes left and the playing bit at chosen cycles for blocks and for a file of known length, each format, pause, period 0, running out, a late block, a change of period, split samples, and a cycle that goes backward; then add the shared type. `go test ./internal/sound` passes.
- [x] 1.2 Test the registers in `internal/computer`: read-back, masks, captured high byte, power-on level, the block and clear commands, a block that does not fit, an unknown command, a block read from main memory with RAMRD on, no cycles added, and reset at program end; then add them, with `Queue` on the sink. Point the tests that use `$0940` as an unused address at `$0950`. `go test ./internal/computer ./internal/soundtest` passes.
- [x] 1.3 Test the renderer: pitch and peak of a tone in each format, stereo average, interpolation, exact silence after the end, volume, room, filter bit 3, the limiter, and that the pinned hash of ADR 0121 has not changed; then render samples. Pin a hash for a recording with samples. Tests pass.
- [x] 1.4 Add samples to the sound benchmark; the whole device stays under 5% of real time on the development Mac.
- [x] 1.5 Test the register and bit names; then add them to `include/kernal.asm` and `include/go65.h` and describe the channel in `docs/kernal.md`. The names tests pass.
- [x] 1.6 Test the file command: the whole file heard from its current position with no later store, the length limit, a shorter file, the handle free at once, close-all while it plays, a block refused, a bad handle, a directory and a `/dev` entry refused, and the host file closed after the end, a clear and a reset; then add it across `internal/osfs`, `internal/monitor`, `internal/computer` and the renderer. Tests pass.
- [x] 1.7 Test that a program drawing on timer ticks has the same frame cycles and pictures with a 44,100 Hz 16-bit stereo file playing as without, and that two recordings have the same bytes. Tests pass.

## 2. Kernal entries

- [x] 2.1 Test WAVPLAY: each accepted format, period for 4,000, 11,025, 22,050 and 44,100 Hz, extra and odd chunks, every refused file in the spec, missing file, directory, no root, handle closed and channel unchanged on error, a file that replaces another, at most 5,000 cycles for a plain header, and zero page kept; then add it with the entry table at `$EA73`. Tests pass.
- [x] 2.2 Test playing to the end with one call while the program computes, a short file, a chunk after the data, and WAVSTOP halfway, twice and with nothing playing; then add WAVSTOP. Tests pass.
- [x] 2.3 Lower the pins in `rom/free_test.go` by exactly the bytes used, at most 360, and note ADR 0122 there. `go test ./rom` passes.
- [x] 2.4 Name the entries in `include/kernal.asm` and describe them in `docs/kernal.md`, with `IOBUF`, `SMPBUSY`, when the sound stops or pauses, and a level for playing beside music. The names tests pass.

## 3. C and play

- [x] 3.1 Test a C program that starts a file with one call and plays notes beside it, and one that gets an error; then add `k_wavplay` and `k_wavstop` to `include/go65.h` and `lib/go65`, and describe them in `docs/c.md`. Tests pass.
- [x] 3.2 Add Godog scenarios for `play`: to the end, stopped by a key, a name with a space, and the three error lines; then write `examples/bin/play.asm` to ADR 0049's rules and add it to `docs/os.md` and `README.md`. The scenarios pass.

## 4. Records

- [x] 4.1 Write ADR 0122 (the device reads the file and why the program does not feed it, queue, period in 1/256 cycle, formats, level, header parsed in ROM, ROM left). List it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 4.2 Update `docs/memory-map.md` (I/O page, ROM ranges) and `docs/hardware.md` (slot table, free slots, sound block, buffer memory, ROM). They agree with the code.
- [x] 4.3 Update the deck slides `memmap`, `kernal`, `kcall`, `hwmap`, `hwfind`, `os`, `glance` and `next` where they changed, and republish those files. The live artifact shows them.

## 5. Integration

- [x] 5.1 Run `make test`, `make lint` and `make bdd`; all pass.
- [x] 5.2 Record part of `carols` with `-wav`, then `play` it and a stereo 44,100 Hz file in a window for the user, and run an animation with a file playing. All sound right, the animation is as smooth as without, and the user hears no breaks (judged by ear; the speaker's gap count was not read).
