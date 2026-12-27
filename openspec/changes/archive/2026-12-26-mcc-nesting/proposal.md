# Proposal

## Why

A random test of `mcc` found that six parentheses inside one another could crash it. Each took 17 calls, nine of them for the levels of the binary operators, and the 6502's stack has 256 bytes.

## What Changes

- The parser compares the levels of operators in a loop, so a parenthesis takes 9 calls. The code it writes is the same.
- What is still too deep is an error, `nested too deeply`.
- The compiler of `-build host` reports a tool that crashes or does not return, and does not type its next line into it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: how deep a source may nest.

## Impact

- `examples/src/mcc/parse.c`, the image of `mcc`, `crates/cc/src/session.rs`, `docs/mini-c.md`
