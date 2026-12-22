# Proposal

## Why

ROM has about 1,050 free bytes (`docs/memory-map.md`), and the two windows that matter are nearly full: the monitor extension has 99 bytes left below `$D900`, the shell 140 below `$E800`. A scan of the four images found the same small routines written several times. Sharing them buys room without moving the memory map.

## What Changes

- Merge duplicated routines, keeping each image's call sites working:
  - hex digit output (`print_hex` in the monitor, `mhex` in the monitor extension, `hexout` in the shell, `ld_hb` in the loader): four copies of about 20 bytes;
  - hex digit parsing (`hexval` in the monitor, `hexv` in the extension): two copies of about 35 bytes;
  - `skipsp` (monitor, extension) and `crout` (monitor, shell).
- Measured and dropped: inline strings for the `puts` call sites and sharing the kernal's `STA MMCMD` setups, which cost more than they save.
- Report the bytes saved per image and the new free ROM.
- No change in behavior: the same output, errors, register values, and addresses of every published entry (syscall table, kernal jump table, `YIELD`).

## Capabilities

### New Capabilities

### Modified Capabilities
- `firmware-rom`: a shared ROM routine is reached at a fixed address, and a standalone monitor does not depend on the shell.

## Impact

`rom/kernal.asm`, `rom/monitor.asm`, `rom/monext.asm`, `rom/shell.asm`, `rom/firmware_test.go`, `docs/memory-map.md`, `docs/deck/slides` (`memmap`, `monitor`, `glance`), a new ADR. Not touched: CPU, Go host, opcodes.
