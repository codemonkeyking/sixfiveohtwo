# Proposal

## Why

`SED` sets D but ADC and SBC stay binary, so NMOS programs that keep BCD scores or clocks compute wrong digits. The README lists decimal mode as missing.

## What Changes

- ADC and SBC honor D with NMOS 6502 decimal behavior in every addressing mode, including invalid BCD digits and the NMOS N, V, Z quirks. No extra cycle.
- ADR 0057. README drops "Decimal mode is not implemented." Godog feature `decimal-mode.feature` and a flag step.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `add-subtract`: decimal ADC and SBC requirements.
- `status-flags`: SED no longer keeps ADC and SBC binary.

## Impact

`internal/cpu/opcode/helpers.go`, `internal/cpu/decimal_test.go`, `features/`, ADR 0057 and indexes, README.
