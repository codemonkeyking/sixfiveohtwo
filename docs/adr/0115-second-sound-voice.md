# 115. A second square-wave voice

Date: 2026-12-22

## Status

Superseded by ADR 0121

## Context

The sound device ([ADR 0114](0114-sound-device.md)) had one voice, so a program could play a tune but no harmony. Its slot `$08D0`–`$08DF` had room to spare.

## Decision

- **Voice 2 repeats voice 1's registers four bytes up.** `SNDCTL2` `$08D4` and `SNDPER2` `$08D6`/`$08D7` work as `SNDCTL` and `SNDPER` do. Each voice latches its own period at a store to its own control register, and a store to one never changes the other. Rejected: one control register with a bit per voice, because every note on one voice would restart the other's wave.
- **The voices add.** Each keeps the level a single voice had, so the sum fits 16-bit samples without clipping, and a program that uses one voice gives the same samples as before. Rejected: halving each voice to keep the peak, which would make existing programs quieter.
- **The sink hears which voice changed.** `Tone(cycle, voice, period)`, voice 0 or 1.
- **No volume, envelope or other waveform.** Two voices are enough for a melody and a harmony.

The rest of ADR 0114 stands: sound follows cycles, both voices reset when a program or GO ends, and the power-on beep uses voice 1.

## Consequences

- Two voices together are twice as loud as one at their peaks.
- Two notes meant to start together start as far apart as the two stores, a few cycles.
- In hardware it is one more divider and output pin, mixed with a resistor.
- `$08D8`–`$08DF` have room for two more voices.
