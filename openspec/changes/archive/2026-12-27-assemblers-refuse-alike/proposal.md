# Proposal

## Why

The host assembler turns wrong source into wrong bytes without a message: `STX $1234,X` becomes a `BRK`, and `LDA #300` loads 44. `asm` refuses these, but takes some lines that the host refuses.

## What Changes

- Both assemblers refuse the same lines with the same words: missing modes, values over a byte or 16 bits, an origin that goes back, malformed `.need`, `.endneed` and `.overlay`, and macro calls with too few arguments.
- The host starts a source without an origin at `$0A00`, not at 0.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assembler`: what is refused.
- `native-assembler`: the same, and a test with odd lines.

## Impact

- `crates/assemble`, `examples/src/asm/`, `examples/bin/asm`, `crates/rom`, ADR 0169
