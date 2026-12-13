# Design

## Context

`opcode.ADC` and `opcode.SBC` are shared by all eight addressing modes, so one change covers them. SBC was `ADC(^value)`.

## Decisions

1. **NMOS, not 65C02.** Follow Bruce Clark's sequences (6502.org "Decimal Mode", appendix A). N and V on ADC come from the intermediate sum; Z from the binary sum; SBC flags are binary.
2. **SBC computes binary flags first,** then replaces A with the decimal result. Splitting `binaryADC` out keeps binary paths unchanged.
3. **Exhaustive test** against a second, VICE-style formula for all A, M, C so both readings of the hardware agree.

## Non-Goals

- 65C02 decimal flags or its extra cycle.
