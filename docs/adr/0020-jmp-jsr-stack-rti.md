# 20. JMP, JSR, stack push/pull, and RTI

Date: 2026-12-07

## Status

Accepted

## Context

The remaining documented NMOS opcodes were JMP, JSR, PHA, PHP, PLA, PLP, and RTI. ADR 0009 kept BRK as a one-byte monitor stop. Flags are stored as booleans, not a packed P. ADR 0019 left PHP/PLP and JMP/JSR unimplemented.

## Decision

`JMP` abs (`$4C`) and ind (`$6C`) set PC. Indirect JMP reads the pointer high byte from the same page when the low address is `$FF` (NMOS wrap, not 65C02). `JSR` (`$20`) pushes `PC+2` (high then low) and jumps. `PHA`/`PLA` push and pull A; `PLA` sets N and Z. `PHP` pushes NV-BDIZC with bits 4 (B) and 5 (unused) set. `PLP` and `RTI` restore N, V, D, I, Z, and C and ignore bits 4–5. `RTI` sets PC to the stacked address with no extra increment. BRK remains a 1-byte GO stop: it does not push the stack or take `$FFFE`/`$FFFF`. `formatState` still omits P. Decimal ADC/SBC and IRQ/NMI remain out of scope.

## Consequences

- Official JMP, JSR, PHA, PHP, PLA, PLP, and RTI encodings execute.
- Programs that expect a hardware BRK interrupt still will not match this monitor stop.
- `formatState` still omits S, P, C, V, D, and I.
