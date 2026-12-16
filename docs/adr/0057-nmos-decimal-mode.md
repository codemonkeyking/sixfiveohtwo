# 57. NMOS decimal mode for ADC and SBC

Date: 2026-12-13

## Status

Accepted

## Context

ADRs 0013, 0018, 0019, and 0020 deferred decimal arithmetic: `SED` set D but ADC and SBC stayed binary. Programs written for a real NMOS 6502 that keep scores or clocks in BCD printed wrong digits. The NMOS part also has well-known quirks in decimal mode that a 65C02 fixes, so "decimal mode" needs a precise definition.

## Decision

With D set, ADC and SBC follow the NMOS 6502 as described in Bruce Clark's "Decimal Mode" tutorial on 6502.org (appendix A, sequences 1 to 3), for every input including invalid BCD digits.

- ADC: A and C come from the BCD-corrected sum. Z comes from the binary sum A + M + C. N and V come from the intermediate result after the low-nibble fix and before the high-nibble fix.
- SBC: A is the BCD-corrected difference. N, V, Z, and C are exactly the binary SBC flags.
- No extra cycle. The extra decimal-mode cycle is a 65C02 behavior.

The code lives in `internal/cpu/opcode` (`ADC`, `SBC`, `decimalADC`) so every addressing mode gets it. Unit tests check every valid BCD pair against plain integer arithmetic and, for all 2 × 256 × 256 inputs, that SBC's N, V, Z, C and ADC's Z follow the binary result. Klaus Dormann's functional test covers the rest when fetched.

## Consequences

- The README no longer says decimal mode is missing. The `status-flags` spec no longer says ADC and SBC stay binary under D.
- `add-subtract` gains decimal requirements; `features/decimal-mode.feature` covers them with a new flag step.
- The kernal and monitor never execute `SED`, so ROM behavior is unchanged.
- A 65C02 mode (valid N and Z, extra cycle) would be a separate decision.
