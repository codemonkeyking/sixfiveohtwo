# 36. Monitor disassemble through host listing

Date: 2026-12-08

## Status

Accepted

## Context

The resident monitor can dump bytes and GO them. Listing those bytes as NMOS instructions needs mnemonics and addressing modes. The monitor image must end at or before `$F7EF`. A 256-entry mnemonic table in ROM would not fit next to the parser. `L` is already load. A trailing `D` would steal examine of addresses such as `$800D`.

## Decision

Parse `D addr` and `D start.end` in `rom/monitor.asm` and yield `$28 = 5` with the range in `$29`–`$2C`. `cpu.js` exports `disassemble(cpu, start, end)` from the same opcode table GO uses (`mnemonic` and `mode` on each `opcodeRow`). `monitor.js` formats those lines and prints each character through `$FDED` so the glyph plane and COUT capture stay as for dump. Unknown opcodes print as `.BYTE $xx` and do not execute.

## Consequences

- Firmware and the host adapter stay in step: ROM parses, JS lists, both still print via COUT.
- The public processor surface includes `disassemble`.
- `800D` remains examine. `L` remains load.
