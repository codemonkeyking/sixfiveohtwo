# Design

## Context

`parse.c` is one-pass recursive descent that emits as it goes: `primary` (with assignment when the name starts an expression), `unary`, `additive`. An operator's left operand is pushed on the soft stack (`MCPUSH`) and the right is in `MCAC`; helpers (`MCADD`, `MCSUB`) pop and combine. `lex.c` returns single characters as their own token and keeps `if`/`else` in the unsupported list. `crt.asm` keeps to zero page `$C0`–`$CF` (MCT0–MCT6 are free scratch). See proposal.md for motivation.

## Goals / Non-Goals

**Goals:** C's precedence for the listed operators, `?:`, `if`/`else`; no change to existing programs' output.

**Non-Goals:** loops, compound assignment (`+=`), `++`/`--`, `unsigned`, the comma operator, `switch`, constant folding.

## Decisions

- **A precedence ladder, one function per level**: `mul`, `add`, `shift`, `rel`, `eq`, `band`, `bxor`, `bor`, `land`, `lor`, `cond`, then `expr`. Assignment keeps its place in `primary` (a name followed by `=`), so `x = a ? b : c` and `x = y = 1` parse. Alternative: precedence climbing with a table; smaller, but the ladder matches the existing code and costs a few bytes per level.
- **Two-character tokens in the lexer**: `T_EQ`, `T_NE`, `T_LE`, `T_GE`, `T_ANDAND`, `T_OROR`, `T_SHL`, `T_SHR`. A single `&`, `|`, `<` or `>` is the one-character token.
- **Helpers in `crt.asm`, not the kernal**: `MCMUL`, `MCDIV`, `MCMOD`, `MCSHL`, `MCSHR`, `MCAND`, `MCOR`, `MCXOR`, `MCNOT` and compare helpers pop the pushed word and leave the result in `MCAC`. The kernal's UMUL/SMUL/UDIV need operands in `$00`–`$07`, which would break the rule that generated code writes no zero page below `$C0`. Multiply is the low 16 bits of a shift-and-add (the same for signed and unsigned); divide works on magnitudes and fixes the signs, with `MCMOD` taking the sign of the left operand. A zero divisor returns `0`. Shifts loop on the count and stop at 16.
- **Comparisons via one signed helper**: `MCLT` sets `MCAC` to 1 when the pushed word is less than `MCAC`; `>`, `<=` and `>=` swap operands or invert it; `==` and `!=` compare both bytes. Each yields 0 or 1, as does `!` and the `&&`/`||` results.
- **Control flow with inverted branch plus `JMP`**: a test loads `MCAC`, `ORA`s the high byte, then `BNE` over a `JMP` to the false label, so a branch never exceeds the 8-bit range. Labels are `L<n>` from one counter per program; `&&`, `||`, `?:` and `if` each take their own. `&&` and `||` reuse the test, so the right side runs only when needed, and then normalize the result to 0 or 1.
- **`if`/`else` as a statement**: `if (e) s` jumps to `L<end>` when false; with an `else` it jumps over it from the true branch. The recursive `statement` call gives dangling-else to the nearest `if` for free. `return` inside keeps using `JMP E_name`.
- **ADR 0087** records the operators, the 0-divisor and shift rules, and the helper convention.

## Risks / Trade-offs

- [`mcc` outgrows its cc65 image] → measure its size after each step against the `$0800`–`$C800` span; the parse ladder is the biggest addition and each level is a few lines. If it gets tight, fold the equal-shape levels into one table-driven function.
- [`x / 0 == 0` hides a bug] → the rule is documented and tested; a trap would need an error path in generated code, which mini-C does not have yet.
- [Signed `char`/`int` mix] → `char` is unsigned and widens to 16 bits, so `char c = 200; c > 100` is true; the same as C on this target.
- [Large code for `if`] → inverted branch plus `JMP` costs 5 bytes per test; accepted for correctness over short branches.
