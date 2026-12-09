# Proposal

## Why

The hex monitor can dump bytes and run them, but it cannot show those bytes as NMOS instructions. An operator depositing or loading a program needs a listing at the `*` prompt without leaving the firmware-owned session or growing a mnemonic table into the `$F000`–`$F7EF` image.

## What Changes

- Add a disassemble command `D addr` and `D start.end` (C64-style). `L` stays load; a suffix `addrD` MUST NOT be used because it is already an examine of that address.
- Parse `D` in `rom/monitor.asm` and keep `monitor.js` as the host adapter that services the yield, formats the listing, and prints it through `COUT`.
- Export a processor listing helper from `cpu.js` so mnemonics and sizes come from the same decode table GO uses.
- Document `D` in the README command table.
- Record the host-format / ROM-parse split as ADR 0036.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `hex-monitor`: Operator can list instructions from memory; invalid-command and COUT requirements include that listing.
- `processor-modules`: Public processor surface includes a listing helper that does not execute.
- `project-readme`: Command list names disassemble.

## Impact

- `rom/monitor.asm` dispatch and a new yield request; image still ends at or before `$F7EF`.
- `monitor.js` yield handling, `handleLine`, and the hosted session pump.
- `cpu.js` / `cpu/*.js` opcode rows (mnemonic and addressing mode) and a new export.
- Unit tests on `handleLine` and the listing helper; Cucumber on `hex-monitor`; README; `docs/adr/README.md`.
- No new npm dependencies.
