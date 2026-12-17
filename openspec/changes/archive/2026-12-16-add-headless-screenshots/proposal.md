# Proposal

## Why

Backlog item 4: `go65` cannot be tested or inspected without a window. `GO65_NO_WINDOW` suppresses the window, but a `.asm` run with piped stdin then shows nothing of the screen, an endless demo never exits, and there is no way to see what the picture looked like.

## What Changes

- A `-headless` flag (same effect as `GO65_NO_WINDOW`) that never opens a window.
- A headless `.asm` run whose output is not a terminal prints the final text page as plain text on stdout.
- A `-screenshot file.png` flag that writes the screen, text or bitmap, as a PNG when the run or session ends.
- A `-cycles n` flag that ends a `.asm` run after about `n` cycles, so endless programs can be captured.
- Headless runs stop painting ANSI when stdout is redirected.

## Capabilities

### New Capabilities
- `headless-run`: running without a window, reading output, bounding a run, and screenshots.

### Modified Capabilities
- `go-host`: the graphical-run window requirement yields to headless mode.

## Impact

- `cmd/go65` (flags, launch), `internal/display` (snapshot rendering), `internal/text` (glyph accessor).
- Standard library `image/png` only; no new dependency. The binary still links Fyne.
- ADR 0084, README, AGENTS.md (the "cannot be used to look things up" note), deck `glance` and `next`.
