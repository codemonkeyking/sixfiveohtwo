# Proposal

## Why

The owner asked for it: "look for packing routines - routines that end the same way can be shared to reduce the usage of ROM". Room in the ROM is what the kernal, the monitor and the loader can still grow into.

## What Changes

- Routines of the kernal, the monitor and the loader share equal beginnings, middles and endings, and some are written shorter with the same result.
- HPLOT, HLINE and RND get faster on the way. No routine that runs often gets a call that it did not have.
- Every entry keeps its address, arguments and results. RND keeps its sequence.
- The test of free ROM records the gain.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `firmware-rom`: how much room the ROM keeps free.

## Impact

- `rom/kernal.asm`, `rom/monitor.asm`, `rom/shell.asm`, `rom/monext.asm`, `rom/rom.bin`, `crates/rom/tests/rom.rs`, `docs/kernal.md`
