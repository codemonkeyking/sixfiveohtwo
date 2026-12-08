# Proposal

## Why

CLC, SEC, and CLV exist, but CLD, CLI, SED, and SEI do not, and A, X, Y, and S cannot copy each other. Programs cannot mask IRQ, record decimal intent, or move values through the index registers.

## What Changes

- Execute implied `CLD` `$D8`, `SED` `$F8`, `CLI` `$58`, and `SEI` `$78`. A reset processor has D and I clear (simulator reset, not the RESET pin).
- Execute implied transfers `TAX` `$AA`, `TAY` `$A8`, `TXA` `$8A`, `TYA` `$98`, `TSX` `$BA`, and `TXS` `$9A`. TAX/TAY/TXA/TYA/TSX set N and Z; TXS does not.
- Incomplete encodings throw and leave the processor unchanged (these opcodes are one byte).
- Move those opcodes to Implemented; delete empty Missing subsections.
- ADC/SBC stay binary. D and I are stored flags only. PHP/PLP, BRK interrupt disable, and JMP/JSR stay out of scope.
- `formatState` still omits X, Y, C, V, S, D, and I.

## Capabilities

### New Capabilities

- `register-transfers`: Copy A, X, Y, and S with TAX, TAY, TXA, TYA, TSX, and TXS.

### Modified Capabilities

- `status-flags`: Reset D and I; CLD, SED, CLI, and SEI.
- `instruction-cycles`: Two-cycle costs for the ten implied encodings.
- `processor-modules`: Flags own CLD/SED/CLI/SEI; registers own transfers.

## Impact

- `createCpu` gains `d` and `i`. `cpu/flags.js` and `cpu/registers.js`.
- ADR for simulator-reset D/I and binary ADC while D is set.
- Unit tests, a short Cucumber walk, and the missing-opcode catalog.
