# Design

## Context

- `sound.Renderer` turns cycles into 44,100 Hz samples for its `Output`s (WAV, speaker). It already handles the cycle count jumping back after a monitor GO and after the power-on beep.
- `display.Snapshot` draws the screen: 640×400 in bitmap mode, 640×384 in text mode.
- A `.asm` run stops in `runHosted`; a session stops in `monitor.Host.pump`. Both pace with `clock.Clock` even without a window.
- In a headless session the poll in `monitor.Start` reports a closed key channel as `halt`, which stops a program at its next frame call. A headless `.asm` run does not have this problem: its frame calls never poll stdin.

## Goals / Non-Goals

**Goals:** picture and sound in step by construction; tests that need no ffmpeg.

**Non-Goals:** flags for frame rate, scale or codec; other containers; scripted key timing; bounding a plain monitor session; a real-time clock that follows cycles.

## Decisions

**ffmpeg as a child process** (chosen by the user). It is portable and adds no module. Rejected: AVFoundation (macOS only, not testable in Linux CI), Motion-JPEG in pure Go (very large files with artifacts), frames plus a WAV (no finished video). `mise.toml` pins the version for this repo; `go65` itself takes whichever `ffmpeg` is on the path. ADR 0117 records it.

**Samples are the video's clock.** The new `internal/movie` recorder is a `sound.Output`: 44,100 / 60 = 735 samples make one frame, whatever `-hz` is. It needs no cycle arithmetic of its own, and cannot drift from the sound. Rejected: counting frames from CPU cycles, which would repeat the renderer's rebasing.

**Hold the last presented picture.** At each presentation the caller first advances the sound to the current cycle, which writes the frames that are due with the old picture, then gives the recorder the new one. Presentations are the points where a window repaints: frame call (BRK), timer halt, key wait, and the slices of a `-cycles` file run. Other slices only advance the sound, so half-drawn screens are not recorded. `runHosted` presents beside `screen.Flush`; the monitor gets one new option, a frame callback called with the cycle count from `showFrame` and at key waits. Closing presents the final screen and writes one last frame.

**Two ffmpeg steps.** During the run, raw 640×400 RGBA frames go to ffmpeg's stdin and become a video-only file, scaled to 1280×800 with nearest neighbor (`libx264`, `yuv420p`; doubling keeps pixel colors sharp in 4:2:0), while samples go to a temporary WAV through `sound.CreateWAV`. At the end a second ffmpeg copies the video and adds the WAV as AAC. Rejected: a second pipe for sound, which is not portable and can deadlock when ffmpeg waits on one input while go65 fills the other.

**Temporary directory beside the output.** Creating it first catches an unwritable path before the run; renaming the finished file into place keeps an old file safe. It is removed on every exit from the run.

**Keys and end.** `-cycles` becomes valid with `-root`. The monitor gets a cycle-limit option that adds up forward cycle changes at its stops, since GO puts the count back, and closes the session at the limit. With a limit set, a closed key channel polls as "no key"; Ctrl+C still interrupts. A large limit lets a program such as `carols` end by itself, because the shell's next key wait then ends the session. Rejected: a separate `-keys` or `-seconds` flag, as piped input and `-cycles` already say both.

**No pacing when nobody watches.** For a headless `-video` launch without a terminal on stdin, `clk.Sleep` does nothing.

## Risks / Trade-offs

- [`carols` and `xmas` shuffle by the real-time clock, so two recordings differ in song order] → documented; the spec promises repeats only for programs that do not read it. Clock programs also show host time, which runs slower than an unpaced video.
- [A program that draws for long without a frame call shows nothing until its next one] → same as in the window; `-cycles` on a file run adds presentations.
- [Encoding may slow a window run] → the recording is unaffected; the README recommends headless.
- [An ffmpeg build without libx264] → its own message is in the error.
- [Ctrl+C in the terminal during a file run kills go65 with no video, and leaves the temporary directory] → same limit as `-screenshot`; use `-cycles`.
