# Proposal

## Why

The simulator can load the accumulator with an immediate byte, and it cannot yet put that value in memory or read it back. Zero-page store and load are the smallest pair that makes the memory useful. A running cycle total needs to start with these instructions so later timing work has a count to build on.

## What Changes

- Execute `STA` zero page (`$85`): write the accumulator to the zero-page address in the operand byte. Leave `N` and `Z` as they are.
- Execute `LDA` zero page (`$A5`): read that zero-page address into the accumulator and set `N` and `Z` from the loaded value.
- Keep a cumulative cycle count on the processor. `LDA` immediate (`$A9`) adds 2. `LDA` zero page and `STA` zero page each add 3.
- Show that total in the formatted processor state. A failed byte sequence still changes nothing, including the cycle count.

## Capabilities

### New Capabilities

- `zero-page-load-store`: Store the accumulator to a zero-page address and load it back, including flags and program-counter movement.
- `instruction-cycles`: Accumulate the documented cycle cost of each instruction that actually runs, starting with `LDA` immediate, `LDA` zero page, and `STA` zero page.

### Modified Capabilities

- None. The repo has no specs yet.

## Impact

- `cpu.js`: decode and execute `$85` and `$A5`, add `cycles` to new processors, and include the total in `formatState`.
- `test/cpu.test.js`: the existing state line gains the cycle total, and new cases cover zero-page transfer, flag preservation, and cycle sums.
- `features/`: Cucumber scenarios for storing a value and loading it back, including the cycle total. This is the first feature, so it adds `@cucumber/cucumber` and the `test:bdd` script already decided in ADR 0004.
- No new addressing modes, opcodes, or cycle-by-cycle bus simulation.
