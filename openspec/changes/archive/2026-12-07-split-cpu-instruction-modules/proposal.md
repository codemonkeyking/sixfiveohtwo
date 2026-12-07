# Proposal

## Why

`cpu.js` now holds shared decode/execute plus every opcode handler. Adding the remaining NMOS set in that one file would mix runtime with instruction families and fight the “one reason to change” rule.

## What Changes

- Keep the public processor API on `cpu.js`: `createCpu`, `executeBytes`, `runFromMemory`, `parseHexBytes`, `formatState`. Callers (`index.js`, `monitor.js`, tests, steps) keep importing `cpu.js`.
- Move opcode handlers into category modules: registers (LDA/STA), flags (CLC/SEC/CLV), branches, math (ADC/SBC/CMP), and control (BRK/RTS/NOP).
- Leave decode, apply, GO, hex parse/format, and `createCpu` in `cpu.js`, which registers the category maps.
- Put shared helpers (`opcodeRow`, `loadAccumulator`, `branch`, `adc`, …) in an internal module that instruction files import. Do not export decode tables or helpers from the public API.
- Update coverage includes, `AGENTS.md`, and add ADR 0014. Supersede the “all instructions live in cpu.js” part of ADR 0003.
- No opcode behavior, cycle, or monitor command changes.

## Capabilities

### New Capabilities
- `processor-modules`: public CPU entry stays `cpu.js`; instruction handlers live in category modules that it registers

### Modified Capabilities

## Impact

- New files under `cpu/`
- `cpu.js` shrinks to runtime + map merge
- `package.json` coverage include
- `AGENTS.md`, `docs/adr/0014-*.md`, `docs/adr/README.md`, ADR 0003 status
- Existing tests should pass without import changes
