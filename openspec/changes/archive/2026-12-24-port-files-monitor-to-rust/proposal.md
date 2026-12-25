# Proposal

## Why

Step 5 of the port to Rust (ADR 0133). The computer runs programs, but has no files, no session and no C. The headless program of step 6 needs all three.

## What Changes

- Four crates join the workspace, each the Rust version of the Go package with its name: `osfs`, the mounted root with its handles, `/dev`, redirects, pipes and program loader; `tty`, which makes a terminal raw; `monitor`, the session that feeds keys and serves the shell's requests; and `cc`, which runs cc65 and keeps a cache of what it built.
- Their tests come with them, with the two ROM tests about `/bin/sh`, and `testroot`, which puts the shell into a test's root.
- A device can use the whole processor during a store, because a write to `/dev/stdout` and a read of `/dev/random` run ROM routines.
- The parity check gets a fifth pair of programs: files, and whole shell sessions over the same roots.
- Three packages: `cap-std` keeps every path inside the root, `rustix` sets the terminal, and `sha2` names cache entries as Go does.

`go65` stays the Go program. Out of scope: its options, pacing, screenshots and recording (step 6), and the window (step 7).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-parity`: files, sessions and C programs.

## Impact

- New: `crates/osfs`, `crates/tty`, `crates/monitor`, `crates/cc`, `crates/testroot`, `internal/parity/sessiontrace`, ADR 0138.
- Changed: `Bus::store` in `crates/cpu`, the file port in `crates/computer`, `Cargo.toml`, `Cargo.lock`, `scripts/gates.sh`, `Makefile`, `AGENTS.md`, `README.md`, the deck.
