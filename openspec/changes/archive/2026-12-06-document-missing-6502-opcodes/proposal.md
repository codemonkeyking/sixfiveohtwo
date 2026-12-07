# Proposal

## Why

A reader of `cpu.js` cannot see, in one place, which official MOS 6502 opcodes the simulator still rejects. That gap list should live as a readable document so later opcode work can be scoped without reconstructing the NMOS map from the handler table.

## What Changes

- Add `docs/missing-6502-opcodes.md`: official NMOS 6502 opcodes and mnemonics not implemented in `cpu.js`, grouped by instruction, with opcode hex and addressing mode.
- State the baseline: MOS NMOS 6502 documented (legal) opcodes only. Do not list 65C02 extensions or undocumented/illegal opcodes.
- Include a short implemented inventory so the missing list is checkable against `cpu.js`.
- Pin the catalog with a `node:test` that the documented missing set equals official legal opcodes minus handlers in `cpu.js`.
- Do not implement any new opcode. Processor behavior, monitor commands, and ADRs stay unchanged.

## Capabilities

### New Capabilities
- `opcode-coverage`: a maintained catalog of official 6502 opcodes the simulator does not yet execute

### Modified Capabilities

## Impact

- New markdown under `docs/`
- One unit test under `test/`
- No change to `cpu.js` handlers, `monitor.js`, `index.js`, or public CPU API
