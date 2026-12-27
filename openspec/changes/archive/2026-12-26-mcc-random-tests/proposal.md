# Proposal

## Why

A throwaway generator of random expressions found a wrong `?:` and a crash in `mcc` within 24 programs, while the c-testsuite and all examples passed. The next changes touch the same parser, so the generator should stay.

## What Changes

- A test in `crates/examples` writes programs of random expressions with a fixed seed, works out each value in Rust, and compares it with what the program prints.
- A second test gives random lines to `asm` and to the host assembler and compares the images.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: expressions of all integer types are checked at random.
- `native-assembler`: random lines assemble as the host assembler does.

## Impact

- `crates/examples/tests/all/random.rs`; they found that a constant shifted by a `long` had the type of the count, fixed in `constop`
