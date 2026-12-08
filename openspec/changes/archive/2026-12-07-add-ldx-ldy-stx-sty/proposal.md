# Proposal

## Why

The simulator can load and store only the accumulator. Index registers do not exist, so programs cannot use X or Y, and the NMOS LDX, LDY, STX, and STY opcodes remain unimplemented.

## What Changes

- Add 8-bit index registers `x` and `y` to processor state, both reset to `$00`.
- Execute `LDX` immediate (`$A2`), zero page (`$A6`), and absolute (`$AE`).
- Execute `LDY` immediate (`$A0`), zero page (`$A4`), and absolute (`$AC`).
- Execute `STX` zero page (`$86`) and absolute (`$8E`).
- Execute `STY` zero page (`$84`) and absolute (`$8C`).
- Loads set N and Z from the loaded value. Stores write X or Y and leave N and Z unchanged.
- Incomplete encodings throw and leave the processor unchanged.
- Move implemented opcodes out of the missing-opcode catalog.

NMOS 6502 has no immediate STX or STY. Indexed modes (`zp,X`, `zp,Y`, `abs,X`, `abs,Y`) are out of scope.

## Capabilities

### New Capabilities

- `index-register-load-store`: Load and store X and Y in immediate (loads only), zero-page, and absolute modes.

### Modified Capabilities

- `instruction-cycles`: Cycle costs for the new LDX, LDY, STX, and STY encodings.

## Impact

- `createCpu` grows `x` and `y` (public CPU API; ADR). `formatState` / `R` still omit X, Y, C, V, and S.
- `cpu/registers.js` and `cpu/helpers.js` register the opcodes; decode and GO already fetch 1- and 2-byte operands.
- Unit tests, Cucumber, `docs/missing-6502-opcodes.md`, and `test/missing-opcodes.test.js`.
- No indexed addressing, transfers (TAX/TAY/…), or monitor register-line changes.
