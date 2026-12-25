# 136. Sound in Rust, with nanomp3 as the decoder

Date: 2026-12-24

## Status

Accepted. Extends ADR 0133. ADR 0126 stays in force for the Go version.

## Context

Step 3 of the port brings the sound device without the speaker. It computes in integers, so the two versions can be compared exactly, all but the MP3 decoder. [ADR 0133](0133-port-the-host-to-rust.md) left the choice between `symphonia` and `nanomp3` to a measurement.

Decoded frame by frame and compared with ffmpeg, both crates are at most 1 step of 32,768 away, mono and stereo. go-mp3 is as near in mono files, but up to 86 steps away in two of our stereo test files.

## Decision

- **`nanomp3-core` 0.2.0 decodes**, pinned exactly, without its default features. It is the first dependency of the workspace. It needs no other package, forbids `unsafe`, allocates nothing, takes one frame at a time, and is under the MIT or Apache 2.0 license. Rejected: `symphonia`, equally exact, with eight packages under it and the MPL 2.0; and a translation of `third_party/go-mp3`, which would keep its error.
- **Our own scan of the headers still decides** what is accepted and how long it lasts, with Go's error texts. Each frame gives exactly the samples that the scan counted. One that wants data from before the start is silent, and any other error ends the sound.
- **Decoded samples may be 2 steps apart in mono and 100 in stereo**, where Go is off. A test holds Rust to within 2 steps of ffmpeg for a mono and a stereo file.
- **A file closes when the renderer drops it.** The renderer owns a `Box<dyn Read>`.
- **Cycle counts wrap where Go's do; other arithmetic is plain**, and debug builds check it. `go65-sound` and `nanomp3-core` are optimized in debug builds too, because the tests render minutes of sound.
- **`soundtrace` is the third pair of parity programs.** It plays random stores, blocks, files, resets and jumps of the clock at six clock rates, and compares every sample, the timeline that programs read, `.wav` files, and the scan of damaged MP3 files. Decoded samples go to files, which the Go program compares within the tolerance.

## Consequences

- When Rust takes over, some stereo MP3 files sound slightly truer. WAV recordings of everything else stay the same byte for byte.
- nanomp3 is young and has one author. Its version changes only with a new measurement, and `symphonia` could replace it.
- Go recovers when its decoder panics. Rust has no such net, so a test decodes 2,000 damaged copies.
