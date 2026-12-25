# Proposal

## Why

Step 4 of the port to Rust (ADR 0133). The computer joins the parts that are ported: it assembles the ROM, puts the devices behind memory, and runs programs. The file system and the monitor of step 5 need it.

## What Changes

- Three crates join the workspace: `rom`, which holds the ROM sources; `computer`, the Rust version of `internal/computer` with banks, memory manager, timer, clock, sound registers, file and standard-I/O ports; and `keyboard`.
- Their tests come with them. Most of them check the 6502 ROM: text, shapes, sprites, turning, arithmetic, printing, and the orbits example against a model. They have to outlive the Go version.
- The parity check gets a fourth pair of programs, which runs whole programs on both computers: every kernal entry with random arguments, random device registers, and the examples for millions of cycles.
- `jiff` gives the local date and time, which Rust's standard library cannot.

`go65` stays the Go program. Out of scope: files on the host (step 5), the ROM itself, and `internal/testroot`, which comes with the file system.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-parity`: whole programs on both computers.

## Impact

- New: `crates/rom`, `crates/computer`, `crates/keyboard`, `internal/parity/machinetrace`, ADR 0137.
- Changed: `Cargo.toml`, `Cargo.lock` with `jiff`, `scripts/gates.sh`, `Makefile`, `AGENTS.md`, `README.md`, the deck.
