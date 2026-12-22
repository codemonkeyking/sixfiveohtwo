# Tasks

Write each task's test first and see it fail for the expected reason.

## 1. Device

- [x] 1.1 In `internal/computer/sound_test.go`, test the registers, latch on `SNDCTL`, short periods, unused bytes, `IsDevice`, the sink's `(cycle, period)` calls and `ResetSound`; then add `sound.go` and route it like the timer. Tests pass.
- [x] 1.2 Add `SNDCTL`, `SNDPER`, `SNDPERH`, `SNDON` to `include/kernal.asm` and `include/go65.h`; a test assembles a program using them and a C program using them builds.

## 2. Samples and files

- [x] 2.1 In a new `internal/sound`, test sample counts and the 440 Hz square wave, silence, changes mid-stream, a backwards cycle and no cost without a writer; then add the renderer. Tests pass.
- [x] 2.2 Test the WAV header, patched sizes, and an unwritable path; then add the writer. Tests pass, and `internal/sound` is in the `Makefile` coverage list.

## 3. Speaker

- [x] 3.1 Add oto v3 to `go.mod` and `internal/sound/speaker`: lazy open, bounded blocking queue, drain on close, one warning on failure. Unit tests cover these with a fake player; `go build ./...` passes.
- [x] 3.2 Check that no CI package is needed: `CGO_ENABLED=0 GOOS=linux go build ./internal/sound/...` passes.

## 4. Host wiring

- [x] 4.1 In `cmd/go65`, test `-wav` (headless file run, `-cycles`, repeatable bytes, bad path, help text) and that headless never opens audio; then add the flag and advance in `runHosted`, slicing when sound is wired. Tests pass.
- [x] 4.2 In `internal/monitor`, test that a slice calls the new sound hook without pacing; then add the option. Tests pass.
- [x] 4.3 Test that a tone left on by a shell program, a stopped program and a monitor GO appears in the WAV up to the end and then stops; then reset and advance sound beside the timer reset. Tests pass.

## 5. Program

- [x] 5.1 Write a failing Godog scenario in `features/sound.feature` for the recorded length and pitch of `examples/beep.asm`; then add the example (notes timed with `TMRHALT`). `make bdd` passes and the notes are audible in a window run.

- [x] 5.2 In `rom`, test that the beep routine stores period 1092, holds the tone for 6 jiffies and leaves it off; then add it at `$EFB0` in `rom/monext.asm` and lower the free-ROM pin by exactly the bytes used. `go test ./rom` passes.
- [x] 5.3 In `cmd/go65`, test that monitor and `-root` boots record one beep with registers and cycle count unchanged, that `mon` adds none and that a `.asm` run has none; then call the routine at boot. Tests pass and the beep is audible in a window run.

## 6. Records

- [x] 6.1 Write ADR 0114 (registers, sample model, boot beep, oto dependency); list it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 6.2 Update `docs/memory-map.md`, `docs/hardware.md` (slot built, divider and speaker output, parts) and `docs/c.md`; each matches the register table in design.md.
- [x] 6.3 Update deck slides `memmap`, `hwmap`, `hwfind`, `examples`, `glance` and `next`, and republish the changed files; the live artifact shows them.

## 7. Integration

- [x] 7.1 Run `make test`, `make lint` and `make bdd`; all pass.
