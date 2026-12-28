# 172. Branches that grow

Date: 2026-12-27

## Status

Accepted

## Context

A branch of the 6502 reaches 127 bytes. `mcc` writes a test before it knows how long the code behind it is, so each was a branch over a `JMP` ([ADR 0087](0087-mini-c-operators-and-if.md)), 5 bytes and a label. 393 of the 447 tests in `cpp` would reach with 2 bytes.

## Decision

- **The assembler chooses.** `JEQ label` is a `BEQ` when that reaches, and else a `BNE` over a `JMP`. There is one for each of the eight branches, in both assemblers, with the names that other 6502 assemblers have as macros.
- **All start short, and grow only when they must.** That gives the fewest long ones, and only one answer, so that the host and `asm` agree although they get there in different ways.
- **`asm` decides in its first pass.** A branch waits until its label comes or is out of reach; what was defined behind it then moves by three bytes. Rejected: a third pass, which would read the whole source once more in every build.
- **Where an address must be final, a branch that still waits is long**: at an origin, at `.overlay`, and at a constant whose value has a name in it. Below `$0200` all are long, so that no label leaves the zero page.
- **The chain heads of the symbol table are in the RAM under the ROM** ([ADR 0158](0158-ram-under-the-rom.md)). The new part of `asm` did not fit otherwise.

Rejected: letting `mcc` count the distance. It writes the test before the code, and would have to hold back what it writes and know the length of each line.

## Consequences

- `cpp` is 1,218 bytes smaller, `mcc` 2,565, `rails` 690, `xmas` 573 and `lunar` 237. A test that jumps is also a cycle or two faster.
- `mcc` writes fewer lines and labels, so `asm` is about 3% faster for the same program.
- A `BEQ` still does not grow, so a branch that is written by hand and does not reach is still an error.
- These eight names cannot be constants.
