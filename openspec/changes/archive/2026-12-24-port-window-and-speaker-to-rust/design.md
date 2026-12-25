# Design

## Context

`internal/display/window` is 343 lines on Fyne, `internal/sound/speaker` 181 on oto. macOS wants the window on the main thread, while the computer and its devices share `Rc`s and cannot move between threads. No window can be opened in CI.

## Goals / Non-Goals

**Goals:** the behavior of the Go window; sharp text; as much as possible tested without a window.

**Non-Goals:** the look of Fyne, menus, copy and paste, a blinking cursor of the host.

## Decisions

### 1. The whole run moves to a second thread

`go65_window::run(work)` calls `work` on a thread with a stack of 8 MiB and stays on the main thread. `work` creates the computer, so nothing has to be `Send`. It gets an `Opener`; only `open` makes the event loop, so a headless run touches no window system, and a source that does not assemble shows no window, as in Go. When the application ends in any way, the main thread hides the window and waits for the work, which then finishes its files. Rejected: running the computer in callbacks of the event loop, which would turn the session inside out.

### 2. `Screen` is shared, and nothing waits for the window

The run and the window share an `Arc<Screen>`: the latest picture, the title, 16 keys, and whether it is closed. Painting replaces the picture and wakes the window. In Go a paint waits until it is drawn; here a slow or hidden window drops frames, and the clock paces the program. `Screen` knows no window, so tests of `crates/go65` use the real one.

### 3. One window size

The window opens at 640×400 points for both modes, so nothing jumps when a program changes the mode. The text page is 640×384 of that, in cells of 8×16 points as in a screenshot. Both are scaled to the largest fit and centered on black. Text cells are whole pixels, and each size gets its own glyphs. Bitmap pixels are enlarged without smoothing.

### 4. JetBrains Mono, drawn by `fontdue`

The owner chose the font from samples. The regular weight is embedded unchanged with its license. `fontdue` gives a coverage for each pixel, which blends the cell's two colors. Glyphs are made once for each size.

### 5. Keys

Printable ASCII comes from the text of the key event, so layouts and Option work. An accent key followed by the space bar, or typed twice, gives its accent (`~` on a German keyboard). The input method of macOS stays off, because with it a held key shows a menu and does not repeat. The table of other keys and Ctrl chords is Go's. Keys with Command are not typed.

### 6. The speaker keeps the output's rate

`cpal` would switch the hardware to the rate that is asked for, which disturbs other programs, and fails where it is not offered. So the speaker takes the default configuration of the output and converts the 44,100 samples a second itself, with a windowed sinc of 32 taps, or passes them through when the rates are equal. The queue, its lead and its limits are Go's.

### 7. Signals

In a window run SIGINT and SIGTERM end the process with exit code 0 at once, as in Go.

## Risks / Trade-offs

- [The glue to winit and cpal is not tested in CI] → it is kept small, and run by hand: a session, a closed window, a song with its gaps counted.
- [Many packages on Linux] → all under permissive licenses; pinned by `Cargo.lock`.
- [macOS only is tried by hand] → Linux is compiled and linted in CI.
