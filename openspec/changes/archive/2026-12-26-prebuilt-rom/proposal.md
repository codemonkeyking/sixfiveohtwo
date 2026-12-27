# Proposal

## Why

Every start assembles the four ROM sources with the host assembler. That takes 6 ms, but it makes the machine depend on an assembler, lets a computer fail to be created, and leaves no file that is the ROM. The layout has settled: the devices and switches that were planned are in.

## What Changes

- `rom/rom.bin` holds `$D000`–`$FFFF`, 12,288 bytes, and is committed. The computer loads it.
- The machine's own `asm` builds it from the four sources, as part of `make tools`. A test compares it with that and with what the host assembler makes.
- Creating a computer cannot fail any more.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `firmware-rom`: the image, and what it has to equal.

## Impact

- `crates/rom`, `crates/computer` (which no longer needs `crates/assemble`), all callers of `Computer::new`, `crates/examples`
- ADR 0161, `docs/hardware.md`, the README, the backlog and the slides `arch`, `glance` and `next`
