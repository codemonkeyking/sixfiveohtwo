# Proposal

## Why

`mcc` writes each test as a branch over a `JMP`, because it does not know how far the label is. Most of them would reach it: about 1.2K of the 36.7K of `cpp` are jumps that nothing needs.

## What Changes

- Both assemblers take `JEQ`, `JNE`, `JCC`, `JCS`, `JMI`, `JPL`, `JVC` and `JVS`: a branch of two bytes when that reaches, and else the opposite branch over a `JMP`.
- `mcc` writes its tests with them.
- The chain heads of `asm`'s symbol table go to the RAM under the ROM, for room.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assembler`: branches that grow.
- `native-assembler`: the same ones.
- `mini-c`: tests are short where they can be.

## Impact

- `crates/assemble`, `examples/src/asm/`, `examples/src/mcc/gen.c`, the images in `examples/bin`, ADR 0172
