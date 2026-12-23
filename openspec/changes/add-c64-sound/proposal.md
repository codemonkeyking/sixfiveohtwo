# Proposal

## Why

Sound is choppy and thin: the device has two square waves at one fixed level that switch on and off at once, and the carols player silences the last 33 ms of every note so that repeated notes are heard apart. The C64's SID avoids both with envelopes, and gets its character from its waveforms and filter.

## What Changes

- Check first whether live playback has gaps that a `-wav` recording lacks, and fix them if so.
- A new sound device at `$0900`–`$093F` with the abilities of a SID and a register layout of our own:
  - three voices, each with triangle, sawtooth, pulse (variable width) and noise waveforms and an attack/decay/sustain/release envelope started by a gate bit;
  - oscillator sync, ring modulation and a test bit;
  - one low-, band- and high-pass filter with cutoff and resonance, which any voice can go through;
  - a master volume;
  - a room that rings, for reverb. The SID had none.
- **BREAKING**: the square-wave device at `$08D0`–`$08DF` is removed and the slot becomes free. `SNDCTL`, `SNDPER` and `SNDON` keep their names and move, so source that starts a tone with them only needs assembling or compiling again. Assembled images that store to `$08D0` go silent.
- **BREAKING**: a new period takes effect at once, not at the next `SNDCTL` store, and that store no longer restarts the wave.
- `carols` and `xmas` play as a pipe organ with a new pedal bass part, long fades and no silent gap between notes. `beep.asm`, `swarm` and the power-on beep move to the new device.
- Recordings made with `-wav` differ from earlier ones, because the sound does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sound-device`: new registers, waveforms, envelopes, filter and volume replace the two square-wave voices.
- `christmas-demo`: notes fade into each other instead of ending in silence, and the songs gain a bass part and an organ sound.

## Impact

- `internal/computer` (registers, sound sink), `internal/sound` (renderer), perhaps `internal/sound/speaker`, and every test that listens to the sink.
- `rom/monext.asm` (power-on beep), `include/kernal.asm`, `include/go65.h`, `examples/beep.asm`, `examples/bin/{carols.h,carols.c,xmas.c,swarm.c}`.
- The I/O page changes: `docs/memory-map.md`, `docs/hardware.md`, `docs/kernal.md`, `docs/c.md`, `README.md`, a new ADR and the deck slides.
- No new dependency. Builds on `add-sprite-rotation`, which touches the same docs, slides and `swarm.c` and should be committed first.
