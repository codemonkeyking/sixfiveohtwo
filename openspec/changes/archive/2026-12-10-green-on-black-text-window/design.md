# Design

## Context

See proposal.md. `internal/display` already dirties on glyph/color/palette stores and `Flush` writes `CSI H` plus `FormatTextPage` (truecolor SGR per cell) to an `io.Writer`. `cmd/go65` attaches that device only for TTY `.asm` runs. The processor must not import a GUI. Stdlib has no window. Tests must stay headless.

## Goals / Non-Goals

**Goals:**

- Glyph-only 80×24 string for the window, independent of palette SGR.
- A paint sink so Flush can update a window or keep ANSI.
- Fyne window on the main thread; CPU GO in a goroutine.
- ADR for the GUI module.

**Non-Goals:**

- Color RAM / palette in the window (next proposal).
- Monitor-only sessions opening a window.
- Keyboard input from the window (RDKEY still uses stdin).

## Decisions

1. **Glyph page vs colored ANSI.** Add `FormatGlyphPage` that maps `$0400`–`$0B7F` the same way as today (`$20`–`$7E` or `.`) and ignores `$D800`/`$E000`. Keep `FormatTextPage` for TTY fallback. **Alternative:** reuse SGR in the window. Rejected: this change is green-on-black only.

2. **Paint sink.** Device holds an optional sink. Flush: if sink set, paint glyph page to it; else CSI-home + `FormatTextPage`. Tests use a recording sink. **Alternative:** always write ANSI and scrape it. Rejected: CSI is not a window.

3. **Fyne `widget.TextGrid`.** Cross-platform window of 80×24 cells, fixed green/black, later per-cell color without swapping engines. New module + ADR 0047. Put Fyne types in `internal/display/window` so `make test` coverage on `internal/display` stays on the device and formatters. **Alternative:** Ebiten pixel blit. Rejected: overkill for text cells. **Alternative:** cgo Cocoa/Win32. Rejected: not portable.

4. **Threads.** Fyne `Run` on the process main thread in `go65`. Hosted GO + clock + Flush on a goroutine; Flush posts the glyph page onto the UI thread. Closing the window ends the file run. **Alternative:** CPU on main, window on a thread. Rejected: macOS wants the UI on main.

5. **When to open.** Graphical `.asm` runs try the window; if create fails, TTY ANSI. Headless tests keep `NewDevice(cpu, writer)` with no sink.

## Risks / Trade-offs

- [Fyne event loop vs clock] → CPU goroutine; Flush is the only cross-thread call and must be UI-safe.
- [Coverage floor vs GUI] → OS window code lives in a subpackage outside the `internal/display` coverpkg; contract tests use a fake sink.
- [CI without a display] → create failure falls back to ANSI; tests never call Fyne `Run`.

## Migration Plan

Operators with a display see a window on `go65 examples/hello.asm`. SSH/CI unchanged. Rollback is revert; TTY path stays.

## Open Questions

None. Window input and per-cell color wait for later proposals.
