# Proposal

## Why

A run can leave a PNG and a WAV behind, but nothing that shows it moving with its sound. A one-off Swift program recorded `xmas` this way; `go65` should do it itself, from the machine rather than the screen, so there are no playback gaps and no window is needed.

## What Changes

- Add `-video file.mp4`: 1280×800, 60 frames a second, H.264 and AAC, for file runs and for monitor and shell sessions, with or without a window.
- Encode with an installed `ffmpeg`. Without one, `-video` is an error before the run starts. Nothing else needs ffmpeg, and no Go module is added.
- Allow `-cycles` with `-root`. In such a session the end of piped input no longer interrupts a program that polls for keys, so `echo xmas | go65 -headless -root examples -cycles n -video xmas.mp4` records it.
- Do not pace a headless `-video` run whose input is not a terminal: it goes as fast as the host and encoder allow.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `headless-run`: adds video recording, and lets `-cycles` bound a shell session.

## Impact

- `cmd/go65` (flags, audio and frame wiring), `internal/monitor` (frame hook, cycle limit, end of input), new `internal/movie`.
- Optional host program: `ffmpeg` with libx264 and AAC, pinned in `mise.toml` (9.1.0, already added). CI does not use mise and does not need it.
- ADR 0117, `README.md`, `AGENTS.md`, `docs/os.md`, and the `glance` and `next` slides. The memory map and hardware design do not change.
