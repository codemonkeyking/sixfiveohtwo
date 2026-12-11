# Proposal

## Why

The text page is still drawn as ANSI in the same terminal as the launch process. That is not a screen: glyphs sit in `$0400`–`$0B7F`, but the operator never gets a dedicated window of 80×24 text. Palette color belongs in a later change; this one only needs a real window with green glyphs on black.

## What Changes

- `go65` opens a host window that shows glyph RAM as 80×24 monospaced text: green on black.
- Window cells use printable ASCII `$20`–`$7E` from `$0400`–`$0B7F`; other bytes show as `.`. Color RAM and the `$E000` palette do not affect the picture yet.
- The existing display device still dirties on glyph, color, and palette stores and flushes into this window when one is attached.
- TTY ANSI paint remains the fallback when a window cannot be created (tests, headless CI).
- README names the window as how operators see the text page.

## Capabilities

### New Capabilities

- `text-window`: a host window that presents glyph RAM as 80×24 green-on-black text.

### Modified Capabilities

- `display-device`: dirty video RAM can paint to a text window instead of only CSI-home ANSI on stdout.
- `go-host`: graphical `.asm` runs attach and flush a text window.
- `project-readme`: document the window as the text-page viewer.

## Impact

`internal/display` (glyph-only page string, window sink), `cmd/go65` (open window on graphical runs), a GUI module plus ADR (stdlib has no window), README, tests that use a fake window instead of a display server. Color nibble rendering stays out of this change.
