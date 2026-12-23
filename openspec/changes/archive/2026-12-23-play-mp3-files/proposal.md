# Proposal

## Why

`play` and WAVPLAY take `.wav` files only, and those are large: the minute of steam train in `examples/bin/whistle.wav` is 2.6 MB, against 0.6 MB as an MP3. `xmas` is to use the smaller file. A 1 MHz 6502 cannot decode MP3 while it plays, so the sound device has to.

## What Changes

- The sample channel gets a command, `SMPMP3` (4), that takes an open MP3 file, sets the channel's format and period from it, and plays it to its end by itself, as `SMPFILE` does for samples.
- WAVPLAY tells the formats apart by the file's first bytes: `RIFF` is read as today, anything else is offered to the device as MP3. There is no new entry point, so `play`, `k_wavplay` and every program that uses them take MP3 files unchanged.
- Accepted: MPEG-1 and MPEG-2 Layer III at 16,000 to 48,000 Hz, mono or stereo, constant or variable bit rate, with or without ID3 tags. Anything else gives `EINVAL`, as now.
- `play`'s texts no longer say WAV only: `usage: play file` and `Not a WAV or MP3 file that can be played`.
- A Go module, `github.com/hajimehoshi/go-mp3`, does the decoding (ADR 0126).
- `xmas` plays `whistle.mp3` instead of `whistle.wav`, which is removed.
- The steam in `xmas` follows the whistle again in the build that `cc` makes with mcc, where it now comes up to 3.1 s late: it is timed by the timer's tick count, not by the frames shown.

Out of scope: MPEG-2.5 (8,000 to 12,000 Hz), Layers I and II, free bit rate, MP3 inside a `.wav` file, seeking, titles from tags, gapless trimming, and making mcc's build of `xmas` lose fewer ticks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sound-device`: a command that plays an MP3 file.
- `wav-playback`: WAVPLAY and `play` accept MP3 files, and `play`'s texts change.
- `christmas-demo`: the steam stays with the whistle in both builds, however late the frames are.

## Impact

- Code: `internal/sound` (frame scan and decoder), `internal/computer` (command; `Take` returns a file that can seek), `internal/monitor`, `rom/kernal.asm` (at most 32 bytes of the 888 free), `examples/bin/play.asm`, `examples/bin/xmas.c`.
- Files: `examples/bin/whistle.mp3` (0.6 MB) is added and `whistle.wav` (2.6 MB) removed.
- Names and docs: `include/kernal.asm`, `include/os.asm`, `include/go65.h`, `examples/lib/mcc/`, `docs/kernal.md`, `docs/c.md`, `docs/os.md`, `docs/memory-map.md`, `docs/hardware.md`, `README.md`, `NOTICE`, the deck.
- Dependency: one module, Apache 2.0, pure Go.
