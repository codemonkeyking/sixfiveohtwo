# 173. Smaller code from mini-C

Date: 2026-12-27

## Status

Accepted

## Context

After [ADR 0172](0172-branches-that-grow.md) the most frequent code of `mcc` was still longer than it had to be. In `cpp`, 406 tests loaded `MCAC` and `MCACH`, 143 of them right after a compare that had the answer in the flags. 219 constants were 8 bytes each. Globals were operands only by way of `MCAC` and a push. The largest programs are near the end of their memory, so size comes before speed.

## Decision

- **A comparison leaves its value in the flags too.** All of them, `MCBOOL` and `MCLNOT` end in `MCTRUE` or `MCFALSE`, which load the low byte last. `gen.c` keeps `truth`, which says so, and a label or a load clears it.
- **A change of the value waits.** Cutting to a byte, extending the sign, `!` and "0 or 1" are noted in `late`, behind the pending operand and the pending push of [ADR 0091](0091-mini-c-overlays.md). A test turns round for `!`, and needs no 0 or 1; a store of a byte needs no cut.
- **A global is a pending operand** like a local. `MCMVA` moves it to where the `D` forms of the operators want it, and `+` uses `MCADAX`.
- **Small constants take a call**: `MCKZ`, `MCKO` or `LDA #n` and `MCKB`. This costs some 15 cycles. Stores of constants to globals and locals do not go through `MCAC` at all.
- **A `switch` whose cases fit a byte** checks the high byte once and compares A.
- **A call of a function that `mcc` wrote before in the same file does not load A** with the bytes of the arguments; only the library reads it.

## Consequences

- `cpp` is 3,108 bytes smaller (36,195 to 33,087 bytes with `-overlay`), `rails` 2,777, `mcc` 2,504, `xmas` 2,118 and `lunar` 1,474, about 4% to 10%.
- What runs is not slower: `cpp` takes 6% fewer cycles for `xmas`, and `asm` 16% fewer, in part because it has fewer lines to read.
- Two values wait now besides the operand, so a new function in `gen.c` that reads `MCAC` or changes it must call `g_flush`, as before. The random programs of `whole.rs` find it when one does not.
