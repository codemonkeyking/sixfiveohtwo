# Proposal

## Why

Test-first work on the C and assembly files of `examples/` was awkward: their tests were Rust programs with C in strings.

## What Changes

- Small test frameworks for C and for assembly, and `tdd`, which runs files of tests in the machine and sums up.
- First suites for the C library, the lines that `cc` queues, the rules of `rails` and `num8.asm`.
- `make tdd`, and the suites as part of `make test`.
- Two errors of `mcc` that the suites found.

## Capabilities

### New Capabilities

- `machine-tests`: tests in C and assembly, and their runner.

### Modified Capabilities

- `mini-c`: headers that are included again, and strings with a NUL inside.

## Impact

- `examples/lib/test/`, `examples/test/`, `examples/bin/tdd.c`, `examples/src/mcc/lex.c`, `crates/examples`, `Makefile`, `AGENTS.md`, `docs/testing.md`, ADR 0183
