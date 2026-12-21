# Proposal

## Why

`LDA #'H'` is rejected by both the host assembler and the native `asm` (`undefined label: 'H'`). Programs must write `$48`, a named constant or `.text`, which hides intent in text-handling code.

## What Changes

- Accept `'c'` as the character's code wherever a number is accepted: in `parseNumber` (`internal/assemble/assemble.go`) and in `number` (`examples/src/asm/enc.c`) of the native `asm`.
- Both comment strippers treat `'` like `"`, so `';'` and `'"'` do not truncate the line or flip the string state.
- A scenario assembles the same source with both assemblers and requires identical images.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `assembler`: character literals as numeric values.
- `native-assembler`: same literal in the accepted syntax; image still matches the host.

## Impact

`internal/assemble/assemble.go`, `examples/src/asm/{enc,read}.c`, `features/asm.feature`, Go tests for `parseNumber`. No new dependency, so no ADR is needed.
