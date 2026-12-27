# Proposal

## Why

During the songs a third of the passes of `xmas` take more than a tick, and one tick in 80 is lost to the picture. The work is uneven: a pass that turns the sky takes 18,000 of the 17,050 cycles of a tick, and one that moves the train 10,000 to 13,000. Each of Santa's 16 pictures takes two ticks.

## What Changes

- The stars turn on more passes, fewer at a time: two where it was three, and one with every other step of the train.
- A picture of Santa and his reindeer is made in three steps.
- The stars go round once in 41 minutes where it was 37.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `christmas-demo`: how many ticks the picture may lose.

## Impact

- `examples/bin/xmas.c`, the recorded digest of its frames in `crates/examples/tests/all/builds.rs`
