# Tasks

## 1. Glyph page

- [x] 1.1 Add `FormatGlyphPage` that returns 24 newline-joined rows of 80 glyphs from `$0400` (`$20`–`$7E` or `.`) and ignores color RAM. Verify `$0400=$41` `$D800=$17` yields first cell `A` with no SGR, and `$00` yields `.`.

## 2. Display sink

- [x] 2.1 Give the display device an optional paint sink. Flush to the sink with `FormatGlyphPage` when set, else keep CSI-home plus `FormatTextPage`. Verify a recording sink shows `A` without CSI, a second flush is a no-op, and no-sink still writes `\x1b[H` plus the glyph.

## 3. Fyne window

- [x] 3.1 Add Fyne, ADR 0047, and `internal/display/window` with an 80×24 TextGrid, green on black, that implements the sink and posts paints on the UI thread. Verify a test sink/grid fill from `FormatGlyphPage` shows `A` at home in green on black without calling `Run`.

## 4. Launch and docs

- [x] 4.1 On graphical `.asm` runs, open the window on the main thread, run GO/clock/Flush on a goroutine, and fall back to TTY ANSI if the window cannot be created. Verify launch tests still paint ANSI without a display, and README names the green-on-black text window.

## 5. Integration

- [x] 5.1 Run `make test`, `make lint`, and `make bdd` and fix failures from this change.
