# 140. The window and the speaker in Rust, with JetBrains Mono

Date: 2026-12-24

## Status

Accepted. Extends ADR 0133 and ADR 0139. Replaces the choice of ADR 0047 for the Rust program.

## Context

Step 7 of the port is what only a window has: the picture, keys, the title, the startup screen, and sound that is heard. The Go program uses Fyne and oto. macOS wants a window on the main thread. ADR 0133 left the font open.

## Decision

- **`winit` 0.30.13 and `softbuffer` 0.4.8**, as ADR 0133 planned. We draw every pixel ourselves.
- **The text page is in JetBrains Mono Regular**, drawn by `fontdue` 0.9.5 at the resolution of the display. The owner of the project chose it from samples. The file is embedded unchanged, with its SIL Open Font License. Rejected: the built-in 8×8 font, which screenshots and videos keep; and the DejaVu Sans Mono of Fyne.
- **The run has a thread of its own.** The main thread waits, and makes an event loop only when the run asks for a window. A headless run or a source that does not assemble touches no window system.
- **The run never waits for the window.** They share the latest picture. A slow or hidden window skips pictures, while the clock paces the program.
- **Both modes have one window size**, 640×400 points, scaled to the largest fit on black. The Go window changes its size with the mode.
- **Closing the window ends the run**, also when the program looks at no key, and so does quitting the application; the recorded files are completed. In Go such a program goes on without a window.
- **Accent keys are put together by us.** The input method of macOS would do it, but then a key that is held shows a menu of accents and does not repeat, which vi needs. Programs read only ASCII, so only the accent itself can come out (`~`, `^`, `` ` ``, `'`, `"`).
- **`cpal` 0.18.2 plays, at the rate that the output has.** It would switch the hardware to 44,100 Hz, which disturbs other programs, so our samples are converted by a windowed sinc of 32 taps. The queue in front of it is that of the Go speaker.

All four are pinned exactly, and under the MIT, Apache or zlib license.

## Consequences

- `Cargo.lock` grows by many packages, most of them for Linux and Windows. On Linux a build needs the ALSA headers (`libasound2-dev`).
- No window and no output can be opened in CI. The tests use the real shared screen, painter, key table, queue and converter; the glue to `winit` and `cpal` is tried by hand, on macOS only.
- `make parity` compares what is painted (cells and bitmaps) and heard (samples), not the window.
- SIGINT and SIGTERM end a window run at once with exit code 0, as in Go; a `-wav` file is not completed then.
