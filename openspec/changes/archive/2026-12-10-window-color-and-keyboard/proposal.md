# Proposal

## Why

The text window is still a green-on-black glyph dump, so palette and color RAM are invisible. RDKEY still blocks on the launch TTY, so a graphical run cannot play from the window alone.

## What Changes

- Window cells use each cell’s glyph plus foreground/background RGBA from color RAM and the `$E000` palette (same mapping as ANSI `FormatTextPage`).
- Window keystrokes fill the kernal key latch the same way as the keyboard device, so RDKEY works without a TTY.
- Enter from the window is a Return key (`$0D`). Ctrl+C or closing the window still ends the file run.
- Graphical `.asm` runs attach the window even when stdin is not a TTY. TTY ANSI and stdin keys remain the fallback when no window exists.
- README names colored window cells and window keys.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `text-window`: per-cell palette colors; window keys for RDKEY.
- `display-device`: sink paint carries glyph and color, not a glyph-only string.
- `keyboard-device`: keys may come from the text window, not only an `io.Reader`.
- `go-host`: open the window without a TTY; RDKEY waits on window keys when attached.
- `project-readme`: document colored window cells and window keyboard.

## Impact

`internal/display` (colored cell page), `internal/display/window` (per-cell style, key queue), `internal/keyboard` (mux window + stdin), `cmd/go65` (window without TTY), README, tests with a fake window/key source. No new GUI library.
