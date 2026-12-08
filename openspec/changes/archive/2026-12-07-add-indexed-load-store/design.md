# Design

## Context

See proposal.md Why. Behavior is `specs/indexed-load-store/spec.md` and the `instruction-cycles` delta. `cpu/registers.js` already has LDA/STA/LDX/LDY/STX/STY in `#`, zp, and abs. `opcodeRow.execute(cpu, operand)` receives the zp byte or abs word. Branch handlers already add extra cycles on `cpu.cycles`. ADR 0016 left indexed modes unimplemented.

## Goals / Non-Goals

**Goals:**
- Shared address helpers for zp index wrap, abs index, `(ind,X)`, and `(ind),Y`
- Page-cross extra cycle only on the loads that NMOS charges
- Sixteen opcodes in `cpu/registers.js`

**Non-Goals:**
- Indexed ADC/SBC/CMP
- 65C02 pointer fetch that does not wrap `$FF`→`$00`
- Changing `formatState`

## Decisions

### Helpers in `cpu/helpers.js`

- `zeroPageIndexed(operand, index)` → `(operand + index) & 0xff`
- `absoluteIndexed(cpu, base, index, extraOnCross)` → `(base + index) & 0xffff`, and if `extraOnCross` and the high bytes differ, `cpu.cycles += 1`
- `readWordZeroPage(cpu, addr)` → little-endian word whose high byte is at `(addr + 1) & 0xff`
- `(ind,X)`: `readWordZeroPage(cpu, (operand + X) & 0xff)`
- `(ind),Y`: `absoluteIndexed` of that word plus Y

Alternative: inline in each opcode — sixteen copies of wrap and page-cross. Rejected.

### Base cycles on the row; extras in the helper

| Mode | Bytes | Base cycles | Extra |
| --- | --- | --- | --- |
| zp,X / zp,Y | 2 | 4 | none |
| abs,X / abs,Y load | 3 | 4 | +1 page cross |
| abs,X / abs,Y store | 3 | 5 | none |
| (ind,X) | 2 | 6 | none |
| (ind),Y load | 2 | 5 | +1 page cross |
| (ind),Y store | 2 | 6 | none |

Same pattern as relative branches. Alternative: compute the full cost in `applyInstruction` — rejected; decode does not know the index.

### Catalog

When a mnemonic has no remaining official opcodes, delete its Missing subsection (do not leave an empty table). LDA, STA, LDX, LDY, STX, and STY then appear only under Implemented.

### ADR 0017; leave 0016 Accepted

0016 still owns X/Y on `createCpu`. 0017 records NMOS zp pointer wrap and indexed cycle rules. `formatState` still omits X and Y.

## Risks / Trade-offs

- [Wrong pointer wrap] → Unit-test `$FF`/`$00` for both `(ind,X)` and `(ind),Y` high bytes.
- [STA charged a load page-cross cycle] → Separate `extraOnCross` flag; tests assert STA abs,X of `$20FF+1` is CYC=5.

## Migration Plan

Ship with `npm test`, lint, BDD, and audit. Rollback is the previous `main`.

## Open Questions

None.
