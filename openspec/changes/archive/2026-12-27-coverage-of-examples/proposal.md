# Proposal

## Why

The 90% of `make test` is for the Rust code only. Nothing says which lines of the C and assembly in `examples/` their tests run.

## What Changes

- `six -coverage file,file` prints for each source file how many of its lines ran, which never did, and which have a branch that only ever went one way.
- `mcc -g` writes the lines of the source into the assembly as comments.
- `make coverage` runs the tests in C and assembly with it.
- No minimum is asked for.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `headless-run`: `-coverage`.
- `mini-c`: `mcc -g`.
- `machine-tests`: `make coverage`.

## Impact

- `crates/assemble`, `crates/cc`, `crates/monitor`, `crates/six`, `examples/bin/mcc.c` and its image, `Makefile`, `docs/testing.md`, ADR 0190
