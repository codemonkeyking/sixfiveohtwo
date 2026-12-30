# Proposal

## Why

For a line that is only `JNE`, the host assembler says `undefined label: ` with nothing behind it, and `asm` says `unknown mnemonic: JNE`. [ADR 0169](../../../docs/adr/0169-both-assemblers-refuse-alike.md) wants the same words from both. `random::odd_lines` fails for seeds that write such a line, as 23 and 33 do.

## What Changes

- Both assemblers say `missing value` where a value has to stand and nothing does: behind the eight branches that grow, behind the other branches, behind `#`, and in a list of `.byte`.
- `asm` no longer calls `JNE` and its like unknown when they have no target.
- The test of odd lines has fixed lines, which it tries with every seed.
- `examples/bin/asm` is built again.

No line that was accepted is refused now, or the other way round.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `assembler`: a requirement that a value that is not there has a message of its own.
- `native-assembler`: the requirement that both refuse the same lines gets a scenario for a branch without a target.

## Impact

- `crates/assemble/src/encode.rs`, `examples/src/asm/enc.c`, the image `examples/bin/asm`
- `crates/assemble/tests/assemble.rs`, `crates/examples/tests/all/random.rs`
- No ADR: this is a fix of what ADR 0169 already decided
