# 19. Clear, set, and register transfers

Date: 2026-12-07

## Status

Accepted

## Context

CLC, SEC, and CLV existed. Decimal and interrupt-disable flags did not. A, X, Y, and S could not copy each other. ADR 0018 left decimal arithmetic unimplemented.

## Decision

`createCpu` adds `d` and `i`, both false. That is a simulator reset, not the 6502 RESET pin (which sets I). `CLD`/`SED` and `CLI`/`SEI` toggle those flags only. ADC and SBC stay binary while D is set. `TAX`/`TAY`/`TXA`/`TYA`/`TSX` copy through `loadRegister` (N and Z). `TXS` writes S from X and does not change flags. `formatState` omits D and I (and still omits X, Y, C, V, and S). Decimal arithmetic remains out of scope.

## Consequences

- Official CLD, SED, CLI, SEI, TAX, TAY, TXA, TYA, TSX, and TXS encodings execute.
- PHP/PLP, BRK interrupt disable, and JMP/JSR remain unimplemented.
