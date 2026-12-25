# 139. The headless program in Rust, compared by whole runs

Date: 2026-12-24

## Status

Accepted. Extends ADR 0133 and ADR 0138.

## Context

Step 6 of the port is the program around the ported layers: `cmd/go65` with its options, pacing, screenshots and recordings, and `internal/movie`. The trace programs of the earlier steps compare layers. Now there are two programs that can be started.

## Decision

- **`crates/go65` is a library with a small `main.rs`.** A run gets a `System`: input, output, environment, sleep and recorder. Tests replace those.
- **Without a window it uses the terminal**, which is what the Go program does when no window can be opened. Step 7 adds the window. `-nosplash` is read and does nothing until then.
- **Options are read by our own code**, as Go's `flag` package reads them, with the same help and errors. Rejected: `clap`, whose syntax and help differ.
- **`png` 0.18.1 writes screenshots.** The colors are first divided by alpha as Go's encoder does it, so the pixels are equal; the files are not (ADR 0133).
- **`signal-hook` 0.4.6 takes SIGINT**, without `unsafe` in our code: it stops a program that the shell runs, and ends `go65` otherwise. The program also ends by SIGPIPE when its output is gone, as Go programs do. Rejected: `ctrlc`, which cannot keep the default action.
- **`internal/parity/runs` compares the programs themselves.** It starts both with the same arguments, input and files, and compares exit code, output, error text, files, WAV bytes, decoded screenshots, and each frame that ffmpeg gets, for which it stands in itself. It is one program, in Go, because there is nothing to generate twice; it goes with Go in step 9.
- **The `rust` job of CI installs Fyne's headers** ([ADR 0055](0055-headless-linux-ci.md)), because the Go program links the window. Rejected: a build tag without the window, which would compare another program than the one that is shipped.

Both packages are pinned exactly and under the MIT or the Apache license.

## Consequences

- The video needs no recorder library: ffmpeg does the encoding in both versions ([ADR 0117](0117-record-video-with-ffmpeg.md)).
- What only a window has is not ported and not compared: its keys, Ctrl+C in it, its title, the startup screen, and the speaker.
- An MP3 file is not in the runs, since its samples may differ a little; `soundtrace` covers it (ADR 0136).
- `cmd/go65` and `internal/movie` now select the Rust gate too.
