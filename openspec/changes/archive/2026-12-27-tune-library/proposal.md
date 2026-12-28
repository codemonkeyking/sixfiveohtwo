# Proposal

## Why

`carols`, `xmas` and `lunar` each need a player of tunes, and there are two of them, both in C. A new note costs `xmas` up to 12,000 cycles. The tunes of `lunar` were turned from abc notation into tables by hand.

## What Changes

- `<tune.h>`, a library in assembly that plays tables of notes on the three voices, each with its own envelope, transposition, breath, vibrato and pulse width sway.
- `/bin/abc`, a program in C that turns abc notation into those tables.
- `carols`, `xmas` and `lunar` play with the library, and the tunes of `lunar` are made by `abc` from `lib/lunar/tunes.abc`.

## Capabilities

### New Capabilities

- `tune-player`: the library and the table of notes.

### Modified Capabilities

- `bin-tools`: `abc`.
- `lunar-new-year-card`: its tunes come from abc.

## Impact

- `examples/src/lib/tune.asm`, `examples/lib/mcc/tune.h`, `examples/bin/{abc,lunar}.c`, `examples/bin/carols.h`, `examples/lib/{carols,lunar}`
- `docs/tune-h.md`, `docs/mini-c.md`, `NOTICE`, ADR 0178
