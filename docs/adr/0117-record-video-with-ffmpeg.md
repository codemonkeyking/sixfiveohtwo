# 117. Record a run as a video with ffmpeg

Date: 2026-12-22

## Status

Accepted

## Context

A run could leave a screenshot ([ADR 0084](0084-headless-mode-and-screenshots.md)) and a WAV ([ADR 0114](0114-sound-device.md)), but nothing that shows it moving with its sound. The Go standard library has no H.264 or AAC encoder. A shell program could not be left to run either: `-cycles` took only `.asm` files, and the end of piped input interrupted any program that polls for keys.

## Decision

- **`-video file.mp4` pipes the run to an installed `ffmpeg`** and writes 1280×800 H.264 at 60 frames a second with AAC sound. ffmpeg is an optional host program, not a Go module; without it `-video` fails before the run. `mise.toml` pins one for this repo, and CI, which does not use mise, tests with a stand-in. Rejected: macOS's AVFoundation (one platform), Motion-JPEG written in Go (very large files with artifacts), and frames plus a WAV (no finished video).
- **Sound samples are the video's clock.** The recorder, `internal/movie`, is one more output of the sound renderer, and 735 samples make a frame. Picture and sound cannot drift, whatever `-hz` is, and cycle counts that go back after a GO need no second treatment.
- **A frame shows the last screen presented**, where a window would repaint: a BRK, a timer halt, a key wait, and the slices of a `-cycles` file run. The picture is drawn again only after a store that changed it.
- **Two ffmpeg steps.** The first takes raw frames on its stdin; the second adds the WAV. One ffmpeg with two pipes can deadlock. The work happens in a temporary directory beside the output, and a rename at the end keeps an older file safe.
- **`-cycles` also bounds a `-root` session.** With it, the end of piped input stops no program; the next key wait after it ends the session. A plain monitor session still has no bound.
- **A headless recording is not paced** unless stdin is a terminal.

## Consequences

- `echo xmas | go65 -headless -root examples -cycles 131000000 -video xmas.mp4` records two minutes in well under one.
- Runs repeat exactly only if the program does not read the real-time clock ([ADR 0075](0075-real-time-clock.md)), which follows the host. `xmas` and `carols` shuffle their songs by it.
- As with `-wav`, a file run that never ends and never presents a frame no longer stops at the host's instruction limit; give it `-cycles`.
- Ctrl+C in a terminal kills a file run before its video is written.
