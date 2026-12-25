# Proposal

## Why

Step 7 of the port to Rust (ADR 0133). The Rust program does everything that the Go one does except what needs a window: its picture and keys, the startup screen, and sound that is heard.

## What Changes

- `crates/window` is the Rust version of `internal/display/window`: a window with the text page or the bitmap, keys, Ctrl+C and the title. It uses `winit` and `softbuffer`.
- The text page is drawn in JetBrains Mono Regular, sharp at the resolution of the display, by `fontdue`. The owner chose it over the built-in 8×8 font and over the font of the Go window. Screenshots and videos keep the 8×8 font.
- `crates/speaker` is the Rust version of `internal/sound/speaker`, with `cpal`.
- `crates/go65` opens the window where the Go program does, types `splash` into a shell that boots in one, and falls back to the terminal when no window can be opened.
- A run ends when its window is closed, also for a program that never looks at keys. In Go such a program goes on without a window.

`go65` stays the Go program.

Out of scope: the feature files (step 8), removing Go (step 9), and a new name.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-parity`: the window and the speaker join.

## Impact

- New: `crates/window` with a font file of 270 KB under the SIL Open Font License, `crates/speaker`, ADR 0140, and the packages `winit`, `softbuffer`, `fontdue` and `cpal` with what they need.
- Changed: `crates/go65`, `Cargo.lock`, `scripts/gates.sh`, `NOTICE`, `AGENTS.md`, `README.md`, `docs/backlog.md`, the deck.
