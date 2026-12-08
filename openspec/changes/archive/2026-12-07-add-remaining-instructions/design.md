# Design

## Context

See proposal.md Why. Behavior is the delta specs. `cpu/control.js` has BRK (no stack), RTS (`pull`), and NOP. `helpers.js` has `pull` but no `push`. Monitor GO already pushes a JSR-style return with a local `pushByte`. Flags live as booleans; there is no packed P or B. ADR 0009 keeps BRK as a 1-byte stop.

## Goals / Non-Goals

**Goals:**
- Handlers in `cpu/control.js` with `flow` for JMP, JSR, and RTI
- Shared `push` and P pack/unpack next to `pull`

**Non-Goals:**
- Hardware BRK/IRQ/NMI vectors
- A stored B flag or `formatState` P
- Changing GO's synthetic return (monitor keeps `pushByte`)

## Decisions

### JMP/JSR/RTI use `flow`

`applyInstruction` only auto-advances PC when `flow` is false. JMP and RTI set PC themselves. JSR sets PC to the operand after pushing `cpu.pc + 2` (still the opcode address when `execute` runs). Alternative: advance then patch — rejected; RTS already uses `flow`.

### Indirect JMP wraps the pointer inside its page

A helper reads the low byte at the operand address and the high byte at `(addr & 0xff00) | ((addr + 1) & 0xff)`, matching NMOS `$xxFF`. Alternative: 16-bit wrap across pages — rejected; that is 65C02.

### PHP/PLP pack NV-BDIZC without a B field

PHP always sets bits 4 and 5. PLP and RTI write N, V, D, I, Z, C from bits 7, 6, 3, 2, 1, 0 and ignore 4–5. Alternative: add `cpu.b` — unused except on PHP/BRK, and BRK still does not push P.

### ADR 0020

Records NMOS JMP wrap, PHP B/unused bits, and BRK remaining a monitor stop after these opcodes exist.

## Risks / Trade-offs

- [JSR uses PC after auto-advance] → Keep `flow` and push from `cpu.pc + 2` in unit tests (`$0800` → stack `$0802`).
- [Indirect JMP reads `$xxFF+1` across pages] → Pin `$6C $FF $30` with `$30FF`/`$3000` vs `$3100`.
- [PLP sets B] → No `cpu.b`; tests only assert N/V/D/I/Z/C.

## Migration Plan

Ship with `npm test`, lint, BDD, and audit. Rollback is the previous `main`.

## Open Questions

None.
