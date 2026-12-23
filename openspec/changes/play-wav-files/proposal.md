# Proposal

## Why

The sound device makes every sound from three voices, so a program cannot play a recording such as a voice, a drum or a train whistle. `-wav` records sound but nothing plays a `.wav` file back.

## What Changes

- The sound device gains a sample channel in the free slot `$0940`–`$094F`: an 8 KB queue in the device that plays at its own pace in CPU cycles. The device fills it by itself from an open file, or a program queues blocks from main memory.
- Samples play beside the three voices with a level of their own, can go through the filter, and follow the volume and the room.
- One kernal call, WAVPLAY, starts a `.wav` file from the mounted root. The file then plays to its end with no further calls and no CPU cycles, so animations and timing are not disturbed. WAVSTOP ends it early. `include/kernal.asm` names them and `include/go65.h` binds them for C.
- A new `/bin/play` command: `play file.wav` plays the file to its end or until a key is pressed.
- Files may be PCM, 8 or 16 bits, mono or stereo (mixed to mono), at 4,000 to 44,100 Hz, of any length. Others are refused with a message.

Nothing existing changes its sound: with no samples queued, recordings keep their bytes.

## Capabilities

### New Capabilities

- `wav-playback`: playing `.wav` files from the file system through kernal entries, C and the `play` command.

### Modified Capabilities

- `sound-device`: a sample channel with a queue, period, level and filter routing; power-on values and mixing include it.

## Impact

- `internal/sound` (queue, renderer), `internal/computer` (registers, sound sink), `internal/osfs` and `internal/monitor` (handing an open file to the device), and the listeners in `internal/soundtest` and tests.
- `rom/kernal.asm` (at most 360 of the 1,248 free ROM bytes), `rom/free_test.go`, `include/kernal.asm`, `include/go65.h`, `lib/go65`, new `examples/bin/play.asm`.
- The I/O page changes: `docs/memory-map.md`, `docs/hardware.md`, `docs/kernal.md`, `docs/c.md`, `docs/os.md`, `README.md`, a new ADR and the deck slides.
- No new dependency. The train whistle in the `xmas` backlog item can use this; it is not part of this change.
