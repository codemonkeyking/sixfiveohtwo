# Design

## Context

- `cmd/go65` opens a window through `openTextWindow`; `window.available` fails when `GO65_NO_WINDOW` is set or Linux has no display.
- A file run gets a display device only with a window or a TTY stdin; otherwise the screen is never shown.
- Terminal monitor and shell sessions already stream CHROUT and COUT to stdout and end at stdin EOF.
- `runHosted` calls the program without a slice: a program that never stops hits `HostLimit` as an error, and one that BRKs each frame runs forever.
- `monitor.StartWindow` calls `ClearPage`; `monitor.Start` does not, so its text bank colors can be black on black.

## Goals / Non-Goals

**Goals:** run and inspect the machine with no window; deterministic screenshots.

**Non-Goals:**
- Building without Fyne/cgo (Linux still needs the headers of ADR 0055).
- Screenshots on demand mid-run (signal, hotkey, shell command, `/dev`). To capture a state, pipe input up to it: stdin EOF leaves the screen as it was.
- Changing how file-run piped input is read (`keyboard.Device.Read` still drops CR and LF).
- Changing clock pacing; tests use `-hz` to go faster.

## Decisions

- **One headless predicate** in `cmd/go65`: the flag or `GO65_NO_WINDOW` skips `openTextWindow`. Passing a parsed options struct down beats more positional parameters. A missing display keeps today's fallback.
- **Live paint or final dump.** Headless file runs attach the ANSI device only if stdin and stdout are terminals (add a `statStdout` seam); otherwise they print `display.FormatGlyphPage`-style plain text after the run. Always dumping would corrupt a live terminal picture.
- **Screenshot renderer** is `display.Snapshot(memory mode, text bank, shown, other) *image.RGBA`, independent of any device or dirty flag. Bitmap reuses `FormatBitmap` (palette alpha included) scaled 2x. Text uses the built-in 8x8 font through a new accessor in `internal/text`, not the program-writable copy in bank 1, matching the window, which uses a host font. Alpha 0 draws opaque, as the window does. Alternative: capture the Fyne canvas with its test driver; rejected, it needs Fyne and its host font in headless runs.
- **When it is written:** once, after the run or session returns, also on a program error (the run error wins if both fail). `-screenshot` also works with a window.
- **`-cycles`** sets `HostedOptions.Slice` in `runHosted`, resumes "slice" stops, and ends successfully once `c.Cycles - start >= n`. Without the flag, behavior is unchanged. Slices count instructions, so the stop point is reproducible. A wall-clock `-timeout` was rejected as not deterministic.
- **ADR 0084** records headless mode, the screenshot format, and the cycle bound.

## Risks / Trade-offs

- The PNG's glyph shapes differ from the window's host font; colors and layout match.
- Ctrl+C in the terminal kills a file run before any screenshot; use `-cycles`.
- A program that reads the RTC or otherwise depends on time can differ between runs despite `-cycles`.
