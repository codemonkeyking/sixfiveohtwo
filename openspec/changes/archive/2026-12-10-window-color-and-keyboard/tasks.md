# Tasks

## 1. Colored cells

- [x] 1.1 Add `FormatCells` (80×24 glyph + fg/bg RGBA from `$D800`/`$E000`) and paint the display sink with that page. Verify `$0400=$41` `$D800=$17` yields `A` with palette 1/7, and a glyph-only ANSI flush still has CSI home when no sink.

- [x] 1.2 Style the Fyne grid per cell from `FormatCells` instead of green-on-black. Verify a test app (no `Run`) shows home `A` with those RGB values.

## 2. Window keys

- [x] 2.1 Queue printable window runes and Enter (`$0D`) on a `KeySource`; Ctrl+C or close ends the source. Verify enqueue `$31` then Fill sets `$27=$B1`, Enter sets `$8D`, and Ctrl+C leaves `$27` empty without calling `Run`.

- [x] 2.2 Let `keyboard.Device` Fill from a `KeySource` when set, mux with stdin when both exist, and keep CR/LF skip on the reader only. Verify window `$31` fills `$B1` with an empty reader, and `$0A` then `$31` from a reader still fills `$B1`.

## 3. Launch and docs

- [x] 3.1 Try the text window on every `.asm` run, not only TTY; wire window keys into the keyboard device. Verify a non-TTY file run with a fake window paints cells and resumes RDKEY from a window `$31`, and README names colored cells and window keys.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd` and fix failures from this change.
