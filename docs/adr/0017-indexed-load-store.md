# 17. Indexed and indirect load/store

Date: 2026-12-07

## Status

Accepted

## Context

LDA, STA, LDX, LDY, STX, and STY existed only in immediate (loads), zero page, and absolute. Indexing and pointer indirection were unimplemented. ADR 0016 still owns X and Y on `createCpu`.

## Decision

Zero-page indexed addresses are `(operand + index) & $FF`. Absolute indexed addresses are `(base + index) & $FFFF`. `(ind,X)` and `(ind),Y` fetch a little-endian pointer on the zero page; the high byte is at `(low + 1) & $FF` (NMOS wrap, not 65C02). Loads in abs,X/Y and `(ind),Y` add one cycle when the index crosses a page. Indexed stores do not. `formatState` still omits X and Y.

## Consequences

- All official LDA/STA/LDX/LDY/STX/STY opcodes execute.
- Indexed ADC/SBC/CMP remain unimplemented.
