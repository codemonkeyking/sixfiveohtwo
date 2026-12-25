# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. Crates

- [x] 1.1 Port the tests of registers and timeline; then those modules of `crates/sound`. They pass.
- [x] 1.2 Port the tests of the renderer (cycles, waves, envelopes, sync, ring, filter, room, mixing, reset) with the pinned SHA-256 sum of the long sound; then voices, filter, room and renderer. They pass.
- [x] 1.3 Port the tests of the sample channel with its pinned sum, and of `.wav` files; then those modules. They pass.
- [x] 1.4 Add `nanomp3-core` 0.2.0 without default features. Port the tests of MP3 files, add a stereo file with ffmpeg's decoding, made as the README of the test files says, and decode 2,000 damaged copies; then the scan and reader. They pass, and `cargo tree` shows one new package.
- [x] 1.5 Port `soundtest` with its test. It passes.
- [x] 1.6 Write ADR 0136 (decoder, tolerance, files that close when dropped, overflow) and list it in `docs/adr/README.md` and `AGENTS.md`; name nanomp3 and minimp3 in `NOTICE`. The links resolve.

## 2. Parity

- [x] 2.1 Write `soundtrace` in both languages with the four kinds of blocks, and the comparison of decoded MP3 files. Run by hand, both agree.
- [x] 2.2 Add the pair to `make parity`. It fails with a named case for each of: a filter that rounds down, an envelope rate that is off by one, and a decoded level that is 1% too high.

## 3. Gates and docs

- [x] 3.1 Change `scripts/gates_test.go` for `internal/sound`, `internal/soundtest`, `third_party/go-mp3` and the speaker; then `scripts/gates.sh`. `go test ./scripts` passes.
- [x] 3.2 Update `AGENTS.md`, `README.md` and `docs/backlog.md`, and the deck slides `glance`, `arch` and `next`, and republish those. The live artifact shows them.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, `make bdd` and `make rust`; all pass, and `make rust` takes under a minute with a warm build.
