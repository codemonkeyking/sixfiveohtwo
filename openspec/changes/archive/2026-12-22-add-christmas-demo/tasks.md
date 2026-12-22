# Tasks

Write each task's test first and see it fail for the expected reason.

## 1. Second voice

- [x] 1.1 Record `examples/beep.asm` with `-wav` before any code change and pin the hash of the file in a `cmd/go65` test; it passes now and must keep passing.
- [x] 1.2 In `internal/computer/sound_test.go`, test voice 2's registers, its own latch, independence from voice 1, unused bytes, the sink's voice argument and `ResetSound` with both on; then add the voice and update the sinks in `rom` and `features`. Tests pass.
- [x] 1.3 In `internal/sound`, test that two voices give the sum of each alone, that stopping one leaves the other's wave unbroken, and a rebase with both on; then mix them. Tests pass, with 1.1.
- [x] 1.4 Add `SNDCTL2`, `SNDPER2` and `SNDPER2H` to `include/kernal.asm`, and `SNDCTL2` and `SNDPER2` to `include/go65.h`; the assembler and C name tests cover them.
- [x] 1.5 Write ADR 0115 and list it in `docs/adr/README.md` and `AGENTS.md`. Update `docs/memory-map.md`, `docs/hardware.md` and `docs/c.md`; the addresses match design.md.

## 2. Carols

- [x] 2.1 In `internal/cc`, build and run `carols.c` with a sound sink and check Jingle Bells: melody against note names in the test, pitch within 1%, tick-exact lengths, gaps, both parts equal in length and sounding together for at least half the song. Then add `examples/bin/carols.h` (period table, player, Jingle Bells) and `carols.c`. The test passes.
- [x] 2.2 Extend the test to the other four songs, in order, with their titles on the text page and both voices off at the end; then add them with an origin comment each. The test passes.
- [x] 2.3 Test that a key in the middle of a note ends `carols` within two ticks with both voices off, the timer stopped and `KEYLAT` clear; then add the key check. The test passes.
- [ ] 2.4 Record `carols` with `-headless -root examples -wav` and ask the user to listen; adjust the songs until they approve.

## 3. Tree

- [x] 3.1 Test the first frame of `xmas.c`: `VIDMOD` 1, star above tiers above presents, trunk, at least 12 lights, three present colors, within 5 seconds of cycles; then draw the scene. The test passes, and a `-screenshot` looks like a tree.
- [x] 3.2 Test 60 frames of blinking: every group changes, groups differ at some frame, and the page bytes and palette slots 0–15 do not change; then add the lights. The test passes.
- [x] 3.3 Test that `xmas` plays the first song as `carols` does (lengths within 4 ms), returns to Jingle Bells after Silent Night, and never takes more than one tick for a pass; then add the music. The test passes.
- [x] 3.4 Test that a key ends it within two ticks with both voices off, the timer stopped, `KEYLAT` clear and `VIDMOD` 0; then add the exit. The test passes.

## 4. Shell, docs and deck

- [x] 4.1 Add a Godog feature for `carols` running to its end and for a key quitting `xmas` back to a clean prompt; `make bdd` passes.
- [x] 4.2 Add both programs to `README.md` and `docs/c.md`; the commands shown there run.
- [x] 4.3 Update deck slides `memmap`, `hwmap`, `hwfind`, `examples`, `glance` (115 ADRs) and `next`, and republish the changed files; the live artifact shows them.

## 5. Integration

- [x] 5.1 Run `make test`, `make lint` and `make bdd`; all pass.
