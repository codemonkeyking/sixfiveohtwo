# 114. A square-wave sound device and a power-on beep

Date: 2026-12-22

## Status

Accepted; its registers, square waves and sink are superseded by ADR 0121

## Context

Programs could not make a sound. [hardware.md](../hardware.md) had reserved I/O slot `$08D0` for one. The standard library has no audio output.

## Decision

- **One voice at `$08D0`–`$08DF`.** `SNDCTL` `$08D0` (bit 0 on) and `SNDPER` `$08D2`/`$08D3`, the period of a full wave in processor cycles. A store to `SNDCTL` starts or stops the tone and latches the period; below 2 is silent. No volume or envelope. The tone resets when a program or GO ends, like the timer.
- **Changes, not samples.** `internal/computer` reports `(cycle, period)` to a sink. `internal/sound` renders 44,100 Hz mono 16-bit from them, so sound lasts as long as its cycles, runs repeat exactly and follow `-hz`. Time waiting for a key adds none.
- **Outputs.** `-wav file.wav` records any run. A window run also plays through `internal/sound/speaker`, which opens the device at the first tone, blocks the program when 400 ms is queued, starts each new sound with 200 ms in reserve so that a late frame does not break a note, keeps silence for only a second after a tone, and warns once if audio fails. Headless runs open no device.
- **Playback uses [`github.com/ebitengine/oto/v3`](https://github.com/ebitengine/oto).** It needs no cgo on Linux: it talks to PulseAudio in Go and loads `libasound.so.2` at run time. Rejected: `beep` (a mixer over oto that nothing here needs), PortAudio (a system library to install), and piping to `afplay` or `aplay` (not portable).
- **Power-on beep.** A routine at `$EFB0` in ROM plays period 1092 for 6 jiffies, the Apple //e bell. The host calls it when it boots the monitor or the shell, and restores the registers and cycle count. It is not a kernal entry, and a `.asm` file run does not beep.

## Consequences

- One new module dependency (with `purego` and a PulseAudio client).
- A tone held across a key wait goes quiet, unlike hardware, because cycles stop.
- A run that is recorded or has a window runs in slices, so a tone that no store interrupts is still produced; slices do not pace.
- 24 bytes of ROM are used (4,071 free).
