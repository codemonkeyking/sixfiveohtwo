# Proposal

## Why

Programs can draw, read keys and keep time, but cannot make a sound. `docs/hardware.md` has reserved I/O slot `$08D0` for one (backlog item 6, D4).

## What Changes

- A one-voice square-wave device at `$08D0`: an on bit and a period in CPU cycles.
- Window runs play it through the host's speakers.
- A new `-wav file.wav` flag writes the sound of any run to a file, headless included.
- The tone stops when a program or GO ends.
- A power-on beep like the Apple //e's when `go65` boots into the monitor or the OS shell.
- Names in `include/kernal.asm` and `include/go65.h`, and an `examples/beep.asm`.
- A new Go dependency for audio output (`github.com/ebitengine/oto/v3`), which needs no cgo on Linux.

## Capabilities

### New Capabilities
- `sound-device`: the tone registers, what they sound like, and how the host plays or records them.

### Modified Capabilities
- `headless-run`: a run can write its sound to a WAV file.

## Impact

`internal/computer` (device), new `internal/sound` (samples, WAV) and `internal/sound/speaker` (playback), `rom/monext.asm` (beep routine) and the free-ROM pins, `cmd/go65` (flag, wiring, boot beep), `internal/monitor` (advance sound at run slices), `go.mod`, `Makefile` coverage list, docs, ADR 0114, hardware design and deck.
