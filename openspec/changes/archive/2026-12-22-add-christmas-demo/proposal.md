# Proposal

## Why

The sound device has one voice and only a three-note example, so programs cannot play harmony. A holiday demo in C shows two-part music, hires drawing, the timer and palette animation working together (backlog item 10).

## What Changes

- A second square-wave voice at `$08D4`–`$08D7`, with its own on bit and period, mixed with the first. Programs that use only the first voice sound exactly as before.
- Names for it in `include/kernal.asm` and `include/go65.h`.
- `examples/bin/carols.c` plays five Christmas songs in two-part harmony and prints each title: Jingle Bells, O Christmas Tree, Deck the Halls, We Wish You a Merry Christmas, Silent Night.
- `examples/bin/xmas.c` draws a Christmas tree with blinking lights and presents below it on the hires page, and plays the same songs until a key.
- `examples/bin/carols.h` holds the songs and the player that both programs share.

Both run from the OS shell as `carols` and `xmas`, like `clock`. Out of scope: volume, envelopes, more than two voices, lyrics, and any new kernal or ROM routine.

## Capabilities

### New Capabilities
- `christmas-demo`: the carol player program and the hires tree program, what they show and play, and how they end.

### Modified Capabilities
- `sound-device`: a second voice with its own registers, and how the two mix.

## Impact

`internal/computer` (registers, sink), `internal/sound` (mixing), the test sinks in `rom` and `features`, `include/kernal.asm`, `include/go65.h`, three new files in `examples/bin`, `docs/memory-map.md`, `docs/hardware.md`, `docs/c.md`, `README.md`, ADR 0115 and the deck. No new dependency.
