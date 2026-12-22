# Design

## Context

See proposal.md. Host pacing and painting happen only at run stops (BRK, key wait, timer halt, slice). Devices live in `internal/computer`; the window adapter is its own package (`internal/display/window`) so the rest tests without it. The timer (ADR 0113) already counts CPU cycles and `TMRHALT` gives note lengths.

## Goals / Non-Goals

**Goals:** deterministic samples; a protocol an FPGA divider can follow; no cost in programs that make no sound.

**Non-Goals:** volume, envelopes, noise, several voices, a callable bell (no jump-table entry, CTRL-G does nothing), a `/dev` entry.

## Decisions

**Registers mirror the timer.** `SNDCTL` `$08D0`, `SNDPER`/`SNDPERH` `$08D2`/`$08D3`; the period latches on a `SNDCTL` store, so writing two bytes cannot glitch. A period in cycles beats a frequency in Hz: hardware is a counter, and 16 bits reach 15.6 Hz at 1.023 MHz. Constants are `SNDCTL`, `SNDPER`, `SNDPERH`, `SNDON`.

**The beep is 6502, started by the host.** A routine in the free ROM after the IRQ handler (`$EFB0`) sets `SNDPER` to 1092, turns the tone on, calls `WAIT` with 6 and turns it off. 1092 cycles and 0.1 s follow the Apple monitor's bell timing. `cmd/go65` calls it once before an interactive session, after the window is ready, then restores registers and the cycle count. Rejected: calling it from `$F000` (`mon` would beep again) or from the shell cold entry (the monitor boot would not).

**The device reports changes, not samples.** `computer` calls a nil-able sink, `Tone(cycle uint64, period uint16)` (0 = silent). `internal/sound` turns changes into 44,100 Hz mono int16 at amplitude 8192: sample n sits at `start + n*hz/44100` cycles. It renders up to the cycle of each change and of each `Advance(cycle)`. A cycle that goes backwards (the monitor restores the operator's count) moves the base and emits nothing.

**Host advances at stops.** `runHosted` and the session's `Sync` hook advance. Run slices advance sound only, through a new monitor option, because calling `Sync` there would start pacing programs that run unpaced today. `runHosted` slices when sound is wired, so an endless tone with no stops is still produced. The final advance happens before `ResetTimer`'s hooks, which also reset sound, and before the monitor restores the cycle count.

**Playback library: `github.com/ebitengine/oto/v3`**, in `internal/sound/speaker`. The standard library has no audio. Rejected: `beep` (a mixer on top of oto we do not need), PortAudio (an extra system library everywhere), piping to `afplay`/`aplay` (not portable). The context opens at the first tone. The writer blocks when about 200 ms is queued, which keeps a program that never halts in step with what is heard; silence is kept for only a second after a tone, so a quiet program is never slowed; close drains. Tests use a fake writer.

**WAV is streamed.** Write the header, append samples, patch the sizes at close. `-wav` works with or without a window.

## Risks / Trade-offs

- [Linux needs PulseAudio or `libasound.so.2` at run time] → oto loads them without cgo, so builds and CI need no new packages; a missing one is the one-warning case.
- [A tone held through a key wait goes quiet, unlike real hardware] → Document it; ticks already behave this way.
- [A long stretch with no register store is heard late] → Slices bound the delay.
- [Host slower than the clock leaves gaps in live audio] → Accept; WAV is unaffected.
