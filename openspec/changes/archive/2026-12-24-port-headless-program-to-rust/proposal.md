# Proposal

## Why

Step 6 of the port to Rust (ADR 0133). The layers are ported, but nothing in Rust can be started: `go65`'s options, pacing, screenshots and recordings are Go only.

## What Changes

- Two crates join the workspace: `movie`, which records a run with ffmpeg, and `go65`, the program with all options of `cmd/go65`. Their tests come with them.
- Until step 7 the Rust program has no window. Without `-headless` it does what the Go program does when no window can be opened: it uses the terminal.
- The parity check runs the two programs themselves, with the same arguments, input and files, over the examples, and compares all they leave.
- Two packages: `png` writes screenshots, and `signal-hook` lets Ctrl+C stop a shell program without `unsafe` in our code.

`go65` stays the Go program. Out of scope: the window, its keys, the speaker and the startup screen that only a window shows (step 7).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-parity`: whole runs of the program.

## Impact

- New: `crates/movie`, `crates/go65`, `internal/parity/runs`, ADR 0139.
- Changed: `Cargo.toml`, `Cargo.lock`, `scripts/gates.sh`, `Makefile`, the `rust` job of the workflow, `AGENTS.md`, `README.md`, the deck.
