# 18. Arithmetic and binary instructions

Date: 2026-12-07

## Status

Accepted

## Context

ADC, SBC, and CMP existed only in immediate, zero page, and (for ADC/SBC) absolute. AND, ORA, EOR, BIT, shifts, rotates, increment, decrement, CPX, and CPY were unimplemented. Indexed address helpers already wrap zero-page indexes and pointers. There is still no decimal flag.

## Decision

ALU reads reuse the LDA addressing helpers, including NMOS zero-page wrap and a page-cross extra cycle on abs,X/Y and `(ind),Y`. Read-modify-write abs,X always costs 7 cycles and does not add a page-cross extra. BIT copies memory bit 7 into N and bit 6 into V, and sets Z from A AND M, without changing A. Arithmetic stays binary; decimal mode is out of scope until D, SED, and CLD exist.

## Consequences

- Official ADC, SBC, CMP, CPX, CPY, AND, ORA, EOR, BIT, ASL, LSR, ROL, ROR, INC, DEC, INX, INY, DEX, and DEY encodings execute.
- `formatState` still omits X, Y, C, V, and S.
- JMP, JSR, stack, transfers, and interrupt flags remain unimplemented.
