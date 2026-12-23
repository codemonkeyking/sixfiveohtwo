# Proposal

## Why

Booting into the monitor or the OS shell always sounds a 0.1 s beep. Tests and recordings made with `-wav` or `-video` therefore start with a sound that has nothing to do with what they check or show.

## What Changes

- A new `go65` flag, `-nobeep`, boots the monitor or the OS shell without the beep, with or without a window.
- Only the beep is left out. Programs still sound, and a recording is shorter by the 0.1 s of the beep.
- With `.asm` files, which never beep, the flag is accepted and changes nothing.
- Without the flag, the machine beeps as today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sound-device`: the power-on beep can be turned off at launch.

## Impact

- `cmd/go65/main.go`: the flag, its usage line, and the two places that sound the beep. Tests in `cmd/go65/audio_test.go`.
- `README.md`.
- No change to the ROM, the memory map, `internal/`, or dependencies.
