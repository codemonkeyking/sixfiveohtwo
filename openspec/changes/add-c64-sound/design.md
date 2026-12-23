# Design

## Context

`internal/computer` holds the registers and reports `(cycle, voice, period)` to a sink; `internal/sound` renders 44,100 Hz samples from that (ADR 0114, ADR 0115). Sound follows CPU cycles and equal runs give equal bytes. Both stay true. Six test helpers and the Godog steps listen to the sink directly.

Two causes of the choppiness show in the code: square edges with no envelope, and `GAP` in `carols.h`. A third is possible: when the speaker queue runs empty during a sound, it inserts 200 ms of silence before going on. That one needs measuring in a window.

The user chose a layout of our own over SID-compatible registers, the whole SID over a first phase, and removing the old voices over keeping them.

## Goals / Non-Goals

**Goals:** the sound-making parts of a SID, and old source that still works after a rebuild.

**Non-Goals:**
- Playing `.sid` files or C64 player code.
- Matching a particular chip: its nonlinear filter, uneven combined waveforms and envelope-delay bug are left out.
- Reading back an oscillator or envelope (the SID's OSC3 and ENV3), its paddle inputs and external audio input. `RND` and tables cover the usual uses, and leaving them out keeps the synthesizer in the renderer.
- New sound effects for `swarm`.

## Decisions

**One 16-byte slot a voice from `$0900`, and a fourth for shared registers.** Slots are what `docs/hardware.md` says new devices should take, and `base + 16 × voice` is easy to index. The control register and period keep their offsets, 0 and 2, from today's device. Rejected: squeezing three voices into `$08D0`–`$08DF`, which has 16 bytes for at least 18 registers.

| Offset | Voice (`$0900`, `$0910`, `$0920`) | Shared (`$0930`) |
|---|---|---|
| +0 | `SNDCTL` | `SNDVOL` |
| +1 | `SNDDUTY` | `SNDFLT` |
| +2/+3 | `SNDPER`/`SNDPERH` | `SNDCUT`/`SNDCUTH` |
| +4 | `SNDAD` | `SNDRES` |
| +5 | `SNDSR` | |

Voices 2 and 3 add a digit: `SNDCTL2`, `SNDPER2H`. Control bits are in SID order: `SNDGATE` 1, `SNDSYNC` 2, `SNDRING` 4, `SNDTEST` 8, `SNDTRI` `$10`, `SNDSAW` `$20`, `SNDPUL` `$40`, `SNDNOI` `$80`. Filter bits are `SNDLOW` `$10`, `SNDBAND` `$20`, `SNDHIGH` `$40`, `SNDMUTE3` `$80`.

**Periods stay in cycles, for cutoff too.** Note tables carry over, the unit matches the timer, and a cutoff follows a note by copying its period. Rejected: SID frequency numbers, which only pay off with SID compatibility, and Hertz, which would ignore `-hz`.

**`SNDON` becomes `$41` (pulse and gate), and the power-on values make it a square wave.** `beep.asm` and `swarm.c` then need no new setup, and the ROM beep changes only operands, so it still fits its 24 bytes. Rejected: SID-like zeros at reset, where a missed volume store means silence.

**Registers act at once.** Vibrato, slides and width sweeps are plain stores. The few cycles between the two period stores are shorter than a sample.

**The sink hears register stores.** `SoundSink` becomes `Store(cycle, reg, value)` and `Reset(cycle)`, with `reg` counted from `$0900`; the renderer owns oscillators, envelopes and filter. A run that nobody hears still costs nothing. Rejected: synthesis in `internal/computer`, needed only for read-back. Tests that want notes share one decoder in a small test-support package instead of six copies; a note is a gate rising with a waveform and a period of 2 or more.

**Render at 8 × 44,100 Hz and average each 8.** This softens the aliasing of saw and pulse edges and keeps the filter stable. Phase is a 32-bit accumulator per voice, which keeps the wave going across period changes and makes sync and ring modulation single tests. Gate edges are handled at the store, not at the next step, so a gate cleared and set between two steps still retriggers. `Rebase` keeps phases and envelopes.

**A room, which the SID never had** (`SNDROOM`, asked for by the user for a cathedral organ). One register keeps it simple: length and level. It is a network of eight delay lines of 32 to 66 ms that feed each other, after three all-pass stages that spread the attack, run once a sample. Each line loses a little treble each time round, so the bass rings longest. Truncation toward zero makes the tail end. Rejected: a single echo, which is heard as a repeat, not a space; long releases alone, because a voice's tail is cut by its next note; and an effect in the host only, which `-wav` and other programs could not use. The volume comes after the room, so it scales both.

**Integers only.** Go may fuse floating-point operations on arm64 and not on amd64, so floats could give a Mac and CI different bytes. Envelopes step 0–255 at rates worked out from the times in the spec (8 to 32,094 cycles a step), with the SID's slowdown at 93, 54, 26, 14 and 6 for decay and release. The filter is a two-integrator state-variable filter in fixed point, with the cutoff limited to 16 kHz and 1/Q from 1/0.707 down to 1/1.707. It rounds toward zero so that a decayed filter reaches exactly 0; otherwise the speaker would never see silence.

**Voice level stays 8192.** Three voices reach 24,576, which leaves room for resonance before the limiter.

**The carols player is a pipe organ** (asked for by the user after hearing a first version with a plucked pulse and triangle). At each note it clears and sets the gate a few cycles apart. An organ's level is steady, so that alone would not be heard when a pitch repeats; there the gate closes two ticks early with a fast release. Rests and song ends use a slow release, stored to `SNDSR` just before the gate closes, and the pause between songs outlasts it. All three voices go through the low-pass output, which takes the edge off. The bass is a pulse near a square, which has twice the fundamental of a sawtooth of the same height. The exact values are chosen by ear.

**The bass is written an octave up** and played at twice the period, as an organ's 16-foot pedal stop does. The note table then needs no new notes.

## Risks / Trade-offs

- [Rendering costs more: 352,800 steps a second for three voices] → Benchmark it; it must take under 5% of real time on the development Mac. Skip voices with no envelope and an idle filter.
- [Old assembled images go silent] → The release note in the ADR says to rebuild; `/bin` sources are compiled on demand, and the test task checks that the compile cache notices the changed header.
- [`xmas` must finish each pass within a tick] → The player adds a few stores a tick; the existing tick test catches an overrun.
- [Taste cannot be tested] → A listening task with the user before the docs are finished.
- [A key wait stops cycles, so a release freezes there, as tones do today] → Documented; `carols` and `xmas` sleep on the timer.
- [In hardware this needs multipliers and a DAC, not a divider and a pin] → `docs/hardware.md` describes an FPGA block with a delta-sigma output and RC filter.
