# 121. A C64-like sound device

Date: 2026-12-22

## Status

Accepted. Supersedes ADR 0115 and the registers, square waves and sink of ADR 0114.

## Context

Sound was choppy. The device of [ADR 0114](0114-sound-device.md) and [ADR 0115](0115-second-sound-voice.md) had two square waves that switched on and off at once, and the carols player cut 33 ms from the end of each note so that repeated notes were heard apart. The C64's SID has an envelope for each voice, four waveforms and a filter.

Playback had two faults of its own, both of which could leave less than the 200 ms of sound that a window run keeps in reserve, so that a later hiccup broke the sound. The clock made good only stalls of up to 100 ms and dropped longer ones. And a sound that started while a few samples of silence were still queued, as after a compile, got no reserve at all. The speaker counted a break near the start of a run in three of the first live recordings.

## Decision

- **The sound-making parts of a SID, in a layout of our own.** Three voices at `$0900`, `$0910` and `$0920`: `SNDCTL` (gate, sync, ring modulation, test and four waveform bits, in the SID's order), `SNDDUTY`, `SNDPER`, `SNDAD` and `SNDSR`. Shared: `SNDVOL` `$0930`, `SNDFLT` `$0931`, `SNDCUT` `$0932`, `SNDRES` `$0934` and `SNDROOM` `$0935`. Rejected: SID-compatible registers, which would play C64 note tables but give up periods in cycles.
- **Periods in cycles, for the cutoff too.** Note tables carry over, and a cutoff follows a note by copying its period.
- **Registers act at once.** The wave runs on across a change of period, so vibrato and slides are plain stores. Only a change of the gate bit starts or releases the envelope.
- **Friendly power-on values.** Volume 15, pulse width `$80` and sustain 15 make `SNDPER` and `SNDON` (`$41`) enough for a square wave, so older source works when it is built again.
- **A room, which the SID never had.** `SNDROOM` `$0935` holds how long a reverb rings (0.3 to 8 s) and how loud it is; it is off at power-on. Eight delay lines feed each other and lose a little treble each time round. It rings in real time, not CPU cycles, and stops when the program ends. Rejected: a single echo, which is heard as a repeat, and long releases alone, because a voice's tail is cut by its next note.
- **The old device is gone.** `$08D0`–`$08DF` is free. An image assembled before this change is silent until it is built again.
- **The sink hears register stores**, and `internal/sound` holds the oscillators, envelopes and filter. A run that nobody hears computes no sound.
- **Integers only, 8 steps a sample.** Go may fuse floating-point operations on one processor and not on another, which would change a recording's bytes. Averaging 8 steps softens the edges that would alias. A test pins the hash of a second that uses every feature.
- **Left out:** the SID's quirks (uneven combined waveforms, envelope delay, a filter that differs from chip to chip), reading back voice 3, the paddle inputs and the external input.
- **The clock makes good a stall of up to 180 ms** (`clock.MaxLag`), just under what the speaker holds in reserve, and every new sound starts with the whole reserve. The speaker counts its gaps.

## Consequences

- Recordings differ from those made before.
- `carols` and `xmas` play as a pipe organ with a new pedal bass on voice 3. It stands in a room of 4.2 s. There is no silent gap: each note closes and opens the gate, and attacks again from the level it had.
- A second of three filtered voices renders in about 10 ms on an Apple M4.
- A release freezes while a program waits for a key, as a tone always did, because cycles stop. It is cut off when the program returns.
- In hardware the device needs multipliers and a one-bit DAC rather than two dividers, and the room needs about 38KiB of RAM.
