# Proposal

## Why

The whole show takes about eleven minutes. The user wants to choose how many songs play, and to see both trains even with one song.

## What Changes

- `xmas -n songs` plays 1 to 20 of the songs, chosen at random. Without it, all twenty play as before.
- With one song the train with the presents drives off, Santa's train goes all the way round, also when the song is over, and then the curtain closes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `christmas-demo`: the number of songs, and when the curtain closes.

## Impact

`examples/bin/xmas.c`, tests in `crates/examples`, README, `docs/c.md`.
