# 124. Assembler names have any length

Date: 2026-12-23

## Status

Accepted

## Context

Both assemblers took any three letters at the start of a line for a mnemonic, also before an `=`, so `HFG = $1B` failed with "undefined label". [ADR 0074](0074-kernal-names-four-characters.md) worked around that by asking for names of four or more characters. No instruction is ever followed by `=`, so the line was never ambiguous, and the rule kept catching people out.

## Decision

- `name = value` defines a constant for a name of any length, in the host assembler and in `asm`.
- The one exception is the name of an instruction, in either case. `LDA = 5` stops with `a name cannot be an instruction`.
- Example and include files may use short names. They do not define `A`, which as an operand is the accumulator. A test checks that.

## Consequences

- Existing names stay as they are.
- A misspelled instruction followed by `=` now defines a constant instead of failing on that line.
- Names in `include/kernal.asm` are shared with every program that includes it, so a descriptive name is still the better choice there, but nothing enforces it.
