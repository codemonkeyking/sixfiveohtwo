# 87. Mini-C operators, the conditional expression, and if/else

Date: 2026-12-19

## Status

Accepted

## Context

Mini-C ([ADR 0086](0086-mini-c-compiler.md)) had only `+` and `-`, so a program could not choose between two paths. The rest of C's operators and `if`/`else` make programs that compute and branch, and need no change to the calling convention.

## Decision

- **Operators.** `* / %`, `<< >>`, `& ^ |`, unary `~` `+` `!`, the six comparisons, `&&`, `||` and `?:`, with C's precedence. Values stay 16-bit signed.
- **Edge rules.** `/` truncates toward zero and `%` takes the sign of the left operand. `/` and `%` by zero give 0 and do not stop the program, because generated code has no error path. `>>` is arithmetic. A shift count of 16 or more, or a negative one, gives 0 (`-1` for `>>` of a negative value). Comparisons are signed. `&&`, `||`, `!` and the comparisons yield 0 or 1.
- **`&&`, `||` and `?:` skip the side they do not need.** A test loads `MCAC`, ORs the high byte, and jumps over a `JMP`, so no branch is out of range. Labels are `L_<n>` and `K_<n>`.
- **`if (e) s` and `if (e) s else s`.** `s` is a statement or a block; `else if` chains; an `else` belongs to the nearest `if`. `while`, `for` and the rest stay unsupported.
- **Helpers in `crt.asm`.** `MCMUL`, `MCDIV`, `MCMOD`, `MCSHL`, `MCSHR`, `MCAND`, `MCOR`, `MCXOR`, `MCLT`, `MCGT`, `MCLE`, `MCGE`, `MCEQ`, `MCNE` and the one-operand `MCCOM`, `MCLNOT` and `MCBOOL` pop the pushed word, combine it with `MCAC`, and leave the result there. The kernal's multiply and divide need operands in zero page `$00`–`$07`, which generated code does not write, so the helpers use the C temporaries `$C6`–`$CE`.
- **Parser.** Binary levels share one function with a table of helper names, then `&&`, `||` and `?:` get their own. The lexer reads the two-character tokens `== != <= >= && || << >>`.
- **Size.** The cc65 image of `mcc` grew from 15,127 to about 16,700 bytes, well inside `$0800`–`$C800`.

## Consequences

- Programs can compute and branch. Existing programs compile to the same behavior.
- Division and remainder by zero hide the mistake instead of reporting it; a trap needs an error path in generated code.
- Still missing: loops, compound assignment, `++`/`--`, `unsigned`, arrays, structs, globals and the comma operator.
