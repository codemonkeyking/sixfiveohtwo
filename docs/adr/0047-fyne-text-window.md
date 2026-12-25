# 47. Fyne text window for glyph RAM

Date: 2026-12-10

## Status

Superseded by ADR 0140 and ADR 0142

## Context

The host paints the 80×24 text page as ANSI in the launch terminal. Operators need a real window of glyph RAM. The Go standard library has no GUI. Color RAM belongs in a later change; this window is green on black.

## Decision

Depend on Fyne (`fyne.io/fyne/v2`) and present glyph RAM with `widget.TextGrid`. The display device paints a glyph-only page into that grid. Fyne types live in `internal/display/window` so unit coverage on `internal/display` stays on the device and formatters.

## Consequences

- `go65` file runs on a graphical session open a window; headless runs keep TTY ANSI.
- Adding per-cell palette color later can restyle the same grid without swapping toolkits.
- Contributors add the Fyne module only through this ADR’s pin in `go.mod`.
