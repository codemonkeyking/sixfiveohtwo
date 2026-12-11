# Design

## Context

See proposal.md. `Flush` paints `FormatGlyphPage` into a Fyne TextGrid with one green-on-black style. `go65` opens the window only when stdin is a TTY, and `keyboard.Device` only `ReadByte`s that reader. Color RAM and palette already exist for ANSI `FormatTextPage`.

## Goals / Non-Goals

**Goals:**

- One cell list (glyph + fg/bg RGBA) shared by the window; ANSI keeps `FormatTextPage`.
- Window `Canvas().SetOnTypedRune` / named keys (Return, Ctrl+C) into a queue the keyboard device can wait on.
- Open the window for `.asm` runs whenever `Open` succeeds, including piped stdin.

**Non-Goals:**

- Monitor-only sessions using the window.
- Arrow keys, function keys, or PETSCII beyond ASCII plus Return.
- Changing kernal SETCOL/palette semantics.

## Decisions

1. **Colored cells, not SGR scrape.** Add `FormatCells` returning 80×24 `{Ch byte; FG, BG [4]byte}` from glyph RAM, color nibbles, and `ReadPalette`. Window `applyPage` sets per-cell `CustomTextGridStyle`. `Sink.Paint` takes that page (or the CPU and formats inside the device). **Alternative:** parse ANSI. Rejected: the window is not a terminal.

2. **KeySource on the window.** `Screen` holds a buffered `chan byte`. Printable typed runes `$20`–`$7E` enqueue that byte; Return enqueues `$0D`; Ctrl+C closes the source (Fill returns false). Tests enqueue without `Run`. **Alternative:** synthesize stdin. Rejected: that still needs a TTY and fights `haltReader`.

3. **Keyboard waits on window first.** When a `KeySource` is set, `Fill` reads it (still skip CR/LF from a host reader; window Return is `$0D` and is not skipped). Stdin remains the source when no window. Mux stdin+window with `select` only if both are live so a TTY can still type. **Alternative:** window-only when attached. Chosen if both exist: first event wins.

4. **Detach window from TTY.** `startWithFiles` tries `openTextWindow` whenever there are files, not only `tty`. ANSI device still requires `tty`. Fake Open in tests stays.

## Risks / Trade-offs

- [Fyne key events on UI thread vs Fill on CPU goroutine] → buffered channel; Fill blocks on receive; Close/Ctrl+C closes the channel.
- [Default palette vs green phosphor] → examples that never SETCOL still use computer default `$E000` colors, not forced green.

## Migration Plan

Graphical `go65 examples/ttt.asm` uses the window for picture and keys. Headless tests unchanged. Rollback is revert.

## Open Questions

None. Arrows wait for a later change if a program needs them.
