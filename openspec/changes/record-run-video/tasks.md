# Tasks

Write each test first and see it fail for the expected reason.

## 1. Recorder (`internal/movie`)

- [ ] 1.1 Tests with a fake frame writer, then code: 735 samples make one frame, split writes add up, the held picture is repeated, a new picture applies only to later frames, and closing adds one final frame. Verify with `go test ./internal/movie`
- [ ] 1.2 Test, then code: a 640×384 picture is centered on a black 640×400 frame and a 640×400 one fills it
- [ ] 1.3 Tests with a fake `ffmpeg` (the test binary run again as a child), then code: frames reach stdin, the second step gets the video and the WAV, the result is renamed into place, and the temporary directory is gone
- [ ] 1.4 Tests, then code: no ffmpeg, unwritable directory, ffmpeg failing in either step (its message is in the error, an existing output file is unchanged)
- [ ] 1.5 Test that records two seconds with the real ffmpeg and checks size, frame count and streams with `ffprobe`; it skips when they are missing
- [ ] 1.6 Add `internal/movie` to the 90% coverage list in the `make test` target and `AGENTS.md`; `make test` passes

## 2. Bounded shell sessions

- [ ] 2.1 Tests in `internal/monitor`, then code: a cycle limit closes a session whose program never returns, and still counts correctly after a GO puts the cycle count back
- [ ] 2.2 Tests, then code: with a limit, the end of input does not stop a polling program, a later key wait ends the session, and Ctrl+C still interrupts; without one, the end of input interrupts as before
- [ ] 2.3 Tests in `cmd/go65`, then code: `-cycles` is accepted with `-root`, still refused with neither files nor `-root`, and reaches the monitor
- [ ] 2.4 Godog scenario in `features/`: a bounded shell session runs a program that ends on any key until the bound

## 3. `-video` flag

- [ ] 3.1 Test, then code: the monitor's frame callback fires at frame calls, timer halts and key waits with the cycle count, and not at other slices
- [ ] 3.2 Tests with a fake recorder, then code: `-video` parses and is in the usage text; file runs and sessions advance the sound before presenting; the recorder is one more output in `listen`, beside `-wav` and the speaker; it closes after a program error, whose error comes first
- [ ] 3.3 Test, then code: a recorder that cannot start fails before the program runs, with an error naming `-video`
- [ ] 3.4 Test, then code: a headless `-video` run without a terminal never sleeps; a window run and a headless run without `-video` still pace
- [ ] 3.5 Test: a program that changes the screen and starts a tone in the same tick has both within one frame (735 samples) of each other, and two runs give identical frames and samples

## 4. Docs and deck

- [ ] 4.1 Write ADR 0117 (ffmpeg as an optional host program, samples as the clock, `-cycles` for sessions) and add it to `docs/adr/README.md` and the `AGENTS.md` list
- [ ] 4.2 Document `-video`, ffmpeg from `mise install`, and `-cycles` with `-root` in `README.md` and `docs/os.md`, with the `xmas` command and the real-time clock note
- [ ] 4.3 Update the ADR count on `glance` and "just landed" on `next`; republish the changed slides to the deck artifact and check them there

## 5. Integration

- [ ] 5.1 With the ffmpeg from `mise.toml`, record `xmas` headless with `-cycles` and check that it plays with picture and sound in step
- [ ] 5.2 `make test`, `make lint` and `make bdd` pass
