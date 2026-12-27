# Proposal

## Why

The hardware design has a 64K chip of main memory whose top 12 KB are never selected, because the ROM is there. Programs are not short of memory, except for `mcc`: its build has 146 bytes left, and its limits of 210 functions and 210 globals are what fitted.

## What Changes

- 12 KB of RAM lie under the ROM at `$D000`–`$FFFF`. Two soft switches map them in, one for reads and one for writes, as the language card of an Apple II did: `$0808`/`$0809` and `$080A`/`$080B`, with their status at `$0811` and `$0812`.
- The memory manager, the file device and the sample channel follow the switches where they read and write main memory.
- A program turns reads off before it returns or calls the ROM. When one has ended or was stopped, both switches are off.
- `mcc` keeps what it knows of functions and globals there. Its limits rise to 254 of each, and it gets main memory back.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `firmware-rom`: the switches, and what a store to `$D000`–`$FFFF` does while they are on.
- `memory-manager`, `file-device`: bytes aimed at `$D000`–`$FFFF` go to the RAM while its write switch is on.
- `mini-c`: the program limits.

## Impact

- `crates/computer`, `crates/monitor` (the reset, and routines the host calls), `examples/src/mcc/{names,sym,gen,parse}.c`
- `include/kernal.asm`, `include/six.h`, `examples/lib/mcc/six.def`
- ADR 0158, `docs/memory-map.md`, `docs/hardware.md`, `docs/mini-c.md`, `docs/kernal.md`, `docs/review/memory.md`, and the slides `memmap`, `hwmap`, `hwbank`, `glance` and `next`
- No ROM changes.
