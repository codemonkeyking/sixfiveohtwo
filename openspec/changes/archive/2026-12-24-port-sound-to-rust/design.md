# Design

## Context

`internal/sound` is 1,157 lines without the speaker, all in integers but the MP3 decoder, so it can be compared exactly. Its tests pin SHA-256 sums of two long sounds.

## Goals / Non-Goals

**Goals:** the same samples; a device that the computer of step 4 can own.

**Non-Goals:** speed beyond Go's, a better MP3 scan, hearing it.

## Decisions

### 1. `nanomp3-core` decodes

ADR 0133 asked for the one of `symphonia` and `nanomp3` that is nearer to ffmpeg. Both are within 1 step on all twelve files, mono and stereo. `nanomp3-core` without its default features needs no other package, takes one frame at a time, which fits our own scan, and never allocates. symphonia brings eight packages and is under the MPL 2.0. The version is pinned exactly. Rejected: translating `third_party/go-mp3`, 1,900 lines to keep its error in stereo.

### 2. Our scan decides, frame by frame

The scan of frame headers is ported as it is, since it fixes what is accepted and how long it lasts. The decoder gets each frame that the scan found, and each gives exactly the samples that the scan counted. A frame that wants data from before the start is silent, and the sound goes on. Any other error ends the sound, as the spec asks.

### 3. Tolerance

2 steps for mono and 100 for stereo, where the Go decoder is off. Equal rounding is not possible, since the two compute in a different order. A test holds Rust to within 2 of ffmpeg's decoding, for a mono and a new small stereo file.

### 4. Files close when dropped

Go's renderer closes the file it is given. In Rust it owns a `Box<dyn Read>` and drops it at the same moments. Tests count drops.

### 5. Overflow

Go's integers wrap. Where a cycle count can be large the Rust code wraps too; elsewhere it uses plain arithmetic, so that debug builds, which the tests use, find an overflow. The crate is optimized in debug builds, with these checks on, because the tests render minutes of sound.

### 6. Parity

`soundtrace` in both languages:

1. random stores, blocks, files, resets and jumps of the clock at several clock rates, with a digest of the samples after each step;
2. the timeline alone, asked at random cycles;
3. the two long sounds of the tests, through a `.wav` file;
4. the scan of each MP3 test file, damaged copies and hand-made headers, with error texts.

For the samples of MP3 files both programs write what they decode to a directory, and the Go program compares the two directories within the tolerance.

## Risks / Trade-offs

- [`nanomp3-core` is young, with one author] → pinned, small, no `unsafe`, compared with ffmpeg and Go here; `symphonia` measured the same and could replace it.
- [A hostile file] → a panic would end the host; Go recovers from one. 2,000 damaged copies are decoded in a test.
