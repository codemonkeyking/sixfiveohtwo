# Proposal

## Why

`LDA later` above `later = $10` counts as three bytes in the first pass and is written as two, by both assemblers. Every label behind it is then one too high, so that `JMP` and `JSR` go to the wrong place without a word.

## What Changes

- An address with a name that is defined below it keeps the long form, and so does every other use of that name as an address.
- A name with two different values is refused. It moved the labels in the same way.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assembler`: the length of an address, and names with two values.
- `native-assembler`: the same.

## Impact

- `crates/assemble`, `examples/src/asm/`, `examples/bin/asm`, ADR 0171
