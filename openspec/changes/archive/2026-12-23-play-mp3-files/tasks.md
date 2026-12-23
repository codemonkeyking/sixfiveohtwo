# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 5 only.

## 1. Decoder

- [x] 1.1 Make the test files with ffmpeg in `internal/sound/testdata`: 1,000 Hz tones of about a second at each accepted rate, mono and stereo, one with variable bit rate, one with ID3v2 and ID3v1 tags, and refused ones (11,025 Hz, Layer II), under 150 KB in all, with the commands in a README. `ffprobe` shows each format as intended.
- [x] 1.2 Test the frame scan in `internal/sound`: rate, first frame and byte count of each file, tags, zero padding, a last frame cut off, bytes after the last frame, and every refused file in the spec, a frame header in the middle of other data included; then add it. `go test ./internal/sound` passes.
- [x] 1.3 Test the decoding reader: as many bytes as the scan counted, nothing decoded before the first read, a damaged frame and a decoder panic end it without an error the renderer cannot take, and Close closes the file; then add `go-mp3` v0.3.4 and the reader. `go test ./internal/sound` and `go mod tidy -diff` pass.
- [x] 1.4 Write ADR 0126 (decoder module, own scan, command 4, WAVPLAY tells formats apart, accepted files, no hash across processors). List it in `docs/adr/README.md` and `AGENTS.md`, and add go-mp3 to `NOTICE` if it lists modules. The links resolve.

- [x] 1.5 Compare noise at 22,050 Hz with ffmpeg's decoding; then correct the size of padded MPEG-2 frames in a copy of go-mp3 in `third_party/go-mp3`, and record it in ADR 0126 and `NOTICE`. The test passes, and `whistle.mp3` decodes as ffmpeg decodes it.

## 2. Device

- [x] 2.1 Test command 4 in `internal/computer`: control and period for each rate, played from the start after a read of 12 bytes, handle free at once, `SMPLEFT` 0, a block refused, the playing bit to the cycle with no sink, no cycles added, a file that replaces another, a refused file that leaves the playing sound, format and period alone, a bad handle, no file device, and the file closed after a clear and a reset; then add it, with `Take` returning an `io.ReadSeekCloser`. Tests pass, `internal/monitor`, `internal/osfs` and `internal/cc` included.
- [x] 2.2 Test what is heard: pitch and length of each file through the renderer, mono as loud as the same tone in stereo, two recordings with the same bytes, and the pinned hashes unchanged; fix what fails. Add an MP3 case to the sound benchmark; the device stays under 5% of real time.
- [x] 2.3 Test the name `SMPMP3`; then add it to `include/kernal.asm`, `include/go65.h` and `examples/lib/mcc/`. The names tests pass.
- [x] 2.4 Describe the command in `docs/kernal.md` and `docs/memory-map.md`, and the decoder in the bridge, its memory and its rates in `docs/hardware.md`. They agree with the code.

## 3. WAVPLAY and play

- [x] 3.1 Test WAVPLAY with an MP3 file, a refused one, a text file, a file under 12 bytes, a WAVE file that holds MP3, handles all free after each, zero page from `$0A` kept, and the 5,000-cycle limit for both formats; then add the branch in `rom/kernal.asm`. Every earlier WAVPLAY test still passes.
- [x] 3.2 Lower the pins in `rom/free_test.go` by exactly the bytes used, at most 32, and note ADR 0126 there. `go test ./rom` passes.
- [x] 3.3 Add Godog scenarios to `features/wav.feature`: `play tone.mp3` to its end, a key that stops it, a C program that plays one with `k_wavplay`, and the new texts; then change `examples/bin/play.asm`. The scenarios pass.
- [x] 3.4 Say which files play in the comments of `include/kernal.asm`, `include/os.asm`, `include/go65.h` and `examples/lib/mcc/go65.h`, and in `docs/kernal.md`, `docs/c.md`, `docs/os.md` and `README.md`. `grep -rn "\.wav" include docs/*.md README.md` shows no text that still says WAV only.
- [x] 3.5 Update the deck slides `kernal`, `kcall`, `memmap`, `hwmap`, `glance` (126 ADRs, 6502 lines) and `next` where they changed, and republish those files. The live artifact shows them.

## 4. xmas

- [x] 4.1 Make `TestXmasSteamFollowsTheWhistle` decode `whistle.mp3` with the reader of 1.3 and run for the cc65 build and the mcc build, side by side, with the 0.3 s limit for each; mcc's fails on the later blasts. Then play `/bin/whistle.mp3` in `examples/bin/xmas.c`, time the steam by `TMRCNT` and move the blast table by 3 ticks. Both pass, and `TestXmasBuiltByMcc` still does.
- [x] 4.2 Change `TestWhistleRecording` to the MP3 (accepted, 22,050 Hz mono, a minute within 0.2 s, quiet ends), and the other tests and `features/christmas.feature` to its name; then add `whistle.mp3` to git and remove `whistle.wav`. `git grep whistle.wav` finds only ADRs and archived changes.
- [x] 4.3 Update `NOTICE` (how the MP3 was made from the WAV file), `README.md`, `docs/c.md`, and the deck slides `xmas` and `next`, and republish those files. The live artifact shows them.

## 5. Integration

- [x] 5.1 Run `make test`, `make lint` and `make bdd`; all pass.
- [x] 5.2 Play `whistle.mp3` with `play`, and run `xmas` built by `cc`, in a window for the user, who judges that the sound has no breaks and that steam and whistle go together.
