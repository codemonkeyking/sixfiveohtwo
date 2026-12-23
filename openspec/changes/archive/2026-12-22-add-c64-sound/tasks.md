# Tasks

Write each task's test first and see it fail for the expected reason. Start after `add-sprite-rotation` is committed: both touch the same docs and slides. Run the full gates in group 6 only.

## 1. Live playback

- [x] 1.1 Test that the speaker counts each time its queue runs empty while a sound is on, and not at the end of a sound; then add the counter. Tests pass.
- [x] 1.2 Run `carols` for a song in a window with `-wav`, with the counter printed by a temporary line, and compare what is heard with the file. Note the count for the ADR; if it is above 0, write a failing speaker test for the cause and fix it until the count is 0. Remove the temporary line.

## 2. Registers and sink

- [x] 2.1 Test the register map: read-back, masks, unused addresses, power-on values, `IsDevice`, and `$08D0`–`$08DF` free; then move the device to `$0900`–`$093F` with the sink reporting stores and resets. Point the `computer_test.go` checks that use `$0900` as an unused address at `$0940`. `go test ./internal/computer` passes.
- [x] 2.2 Test a shared note decoder for tests (gate edges, period, voice); then use it in the `rom`, `internal/cc`, `cmd/go65` and `features` listeners in place of their own.
- [x] 2.3 Test the names in `include/kernal.asm` and `include/go65.h` for all three voices and the bits; then add them. `sound_names_test.go` and `TestSoundNamesBuild` pass, and a cached `/bin` program is compiled again after the header changes.

## 3. Synthesizer

- [x] 3.1 Test each waveform's shape, pulse widths, combined waveforms, repeatable noise, periods below 2, and a period change that keeps the phase; then render them with 8 steps a sample. Tests pass.
- [x] 3.2 Test the envelope: all 16 attack, decay and release times, sustain levels, retriggering within 10 cycles, no restart without a gate edge, exact silence after release, and times that follow `-hz`; then add it. Tests pass.
- [x] 3.3 Test sync, ring modulation and the test bit, with silent sources; then add them. Tests pass.
- [x] 3.4 Test the filter by measuring tones three octaves either side of the cutoff for each output, resonance at the cutoff, unrouted voices, the limiter, and a tail that ends at exactly 0; then add it in fixed point. Tests pass.
- [x] 3.5 Test volume, the voice 3 mute, the three-voice sum, reset, backward cycles and `Rebase`; then add what is missing. Tests pass.
- [x] 3.6 Pin the hash of a short recording that uses every feature, so that macOS and Linux CI must agree. Add a benchmark; three filtered voices take under 5% of real time.

## 4. Programs

- [x] 4.1 Update `rom/beep_test.go` for the new registers, then the beep in `rom/monext.asm`, still within `$EFB0`–`$EFC7`. `go test ./rom` and the boot beep tests pass.
- [x] 4.2 Replace the `beep.asm` byte-for-byte test with one for its three pitches and lengths; then make `beep.asm` and `swarm.c` build, releasing notes with `SNDPUL`, and fix their comments. Their tests and `features/sound.feature` pass.
- [x] 4.3 Change `christmas_test.go` to the new timing rule, and add tests for a new attack on each repeated note, no silence between notes and the fade at the end; then rework the player in `carols.h` and the ending of `carols.c`. All Christmas tests pass, including the one-tick limit in `xmas`.
- [x] 4.4 Test the bass part (length, range, below the other parts, consonance) and the organ's steady level, early release of repeats and slow last fade; then write the 12 bass parts and rework the instruments in `carols.h`. All Christmas tests pass, including the one-tick limit in `xmas`.
- [x] 4.5 Test the room register (off by default and at level 0, ring time, exact silence, no break, no change of the direct sound); then add it to the device, both includes and the docs. Tests pass and the benchmark stays under 5%.
- [x] 4.6 Test that the carols ring on after a song, are strongest in the bass below 160 Hz and do not clip; then lower and strengthen the pedal and put the organ in a room. All Christmas tests pass.
- [x] 4.7 Record two songs with `-wav`, play `carols` and `xmas` for the user, and adjust the instruments until the user is content.

## 5. Records

- [x] 5.1 Write ADR 0121 (own layout, whole SID, old device removed, integer rendering, what is left out, the result of 1.2). Mark ADR 0114 and ADR 0115 as superseded where it replaces them, and list it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 5.2 Update `docs/memory-map.md`, `docs/hardware.md` (slot table, sound block, output pin, free slots), the sound sections of `docs/kernal.md` and `docs/c.md`, `README.md`, and the Purpose line of `openspec/specs/sound-device/spec.md`. They agree with the code.
- [x] 5.3 Update the deck slides `memmap`, `hwmap`, `hwfind`, `examples`, `xmas`, `glance` and `next` where they changed, and republish those files. The live artifact shows them.

## 6. Integration

- [x] 6.1 Run `make test`, `make lint` and `make bdd`; all pass.
