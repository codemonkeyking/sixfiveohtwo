# Proposal

## Why

Step 3 of the port to Rust (ADR 0133). The computer holds the sound device's registers and its sample timeline, so sound comes before it.

## What Changes

- Two crates join the workspace: `sound`, the Rust version of `internal/sound` (synthesizer, sample channel, filter, room, WAV and MP3 files), and `soundtest`, which hears notes and builds `.wav` files for tests. The speaker stays for step 7.
- `nanomp3-core` 0.2.0 decodes MP3 files. It is the first dependency of the workspace, has none itself, and is MIT or Apache 2.0 licensed without `unsafe`.
- The parity check gets a third pair of programs. They play the same stores, blocks and files on both renderers, and compare every sample and every byte of the recorded `.wav` files. MP3 files are compared sample by sample within a tolerance.

Measured on our files, `nanomp3-core` is within 1 of 32,768 steps of ffmpeg, mono and stereo. The Go decoder is as near in mono, but up to 86 steps away in stereo. So stereo MP3 files will sound slightly truer when Rust takes over. Until then nothing changes for users.

Out of scope: the speaker, the computer's sound registers (step 4), and correcting the Go decoder, which step 9 removes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-parity`: sound joins the processor, assembler and display.

## Impact

- New: `crates/sound`, `crates/soundtest`, `internal/parity/soundtrace`, ADR 0136.
- Changed: `Cargo.lock` with one package, `scripts/gates.sh`, `Makefile`, `NOTICE`, `AGENTS.md`, `README.md`, the deck.
