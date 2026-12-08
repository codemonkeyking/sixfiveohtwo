# Design

## Context

See proposal.md Why. Behavior is `specs/index-register-load-store/spec.md` and the `instruction-cycles` delta. `createCpu` has `a`, flags, `s`, `pc`, `cycles`, and 64KiB memory — no `x` or `y`. LDA/STA live in `cpu/registers.js`; `loadAccumulator` in `cpu/helpers.js` sets A, N, and Z. Decode already handles 2- and 3-byte rows.

## Goals / Non-Goals

**Goals:**
- X and Y on the processor, reset `$00`
- Register the ten NMOS opcodes in the existing registers module
- Reuse N/Z update used by LDA

**Non-Goals:**
- Printing X or Y on `formatState` / `R`
- Indexed addressing or transfers
- Immediate STX/STY (not legal NMOS)

## Decisions

### `x` and `y` on `createCpu`

Add `x: 0` and `y: 0`. Alternative: omit them until first LDX — rejected because tests and GO need stable fields. ADR 0016 records the public CPU API growth. `formatState` stays `A`, `N`, `Z`, `PC`, `CYC` (same as C, V, S).

### Shared load helper

Generalize `loadAccumulator` through `loadRegister(cpu, name, value)` that writes `cpu[name]`, then N and Z. LDA, ADC, and SBC keep calling `loadAccumulator`. LDX/LDY call `loadRegister(cpu, "x"|"y", …)`. Stores write `cpu.memory[addr] = cpu.x` (or `cpu.y`) with no flag update.

Alternative: duplicate N/Z in each opcode — rejected because LDA already owns that update.

### Handlers stay in `cpu/registers.js`

Same family as LDA/STA. Same `opcodeRow` bytes/cycles/missing strings. No decode or GO changes.

| Opcode | Mnemonic | Bytes | Cycles |
| --- | --- | --- | --- |
| `$A2` / `$A0` | LDX / LDY `#` | 2 | 2 |
| `$A6` / `$A4` | LDX / LDY zp | 2 | 3 |
| `$86` / `$84` | STX / STY zp | 2 | 3 |
| `$AE` / `$AC` | LDX / LDY abs | 3 | 4 |
| `$8E` / `$8C` | STX / STY abs | 3 | 4 |

### Catalog and tests

Move those ten opcodes to Implemented in `docs/missing-6502-opcodes.md`. Unit tests cover flags, wrap, incomplete encodings. One Cucumber scenario for a recognizable STX then LDX round-trip.

## Risks / Trade-offs

- [Tests that deep-equal a reset CPU] → Add `x`/`y` only; existing tests assert named fields.
- [JSLint `cpu[name]`] → Keep `loadRegister` with an explicit property, matching bitwise/node options already in helpers.

## Migration Plan

Ship with the usual `npm test`, lint, BDD, and catalog test. Rollback is the previous `main`.

## Open Questions

None.
