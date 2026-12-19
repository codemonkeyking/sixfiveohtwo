# Design

## Context

`parse.c` is one-pass recursive descent that writes assembly as it parses (ADR 0086, 0087). Today a variable is a 16-bit frame slot with only a `char` flag, assignment is a hack in `primary` (a name followed by `=`), the frame size is written in the prologue before the body is parsed, and parameters sit above the locals so their offsets depend on the final locals count. See proposal.md for scope.

## Goals / Non-Goals

**Goals:** the features in the proposal, still in one pass, still in the C memory map (zero page `$C0`–`$CF`).

**Non-Goals:** arrays and `struct` declarations, function pointers, `unsigned`, `goto`, labels, constant folding, and a second pass.

## Decisions

- **Frame size and offsets as assembler constants.** A function ends by emitting `FS_<name> = n`, and its prologue and epilogue use `LDA #FS_<name>`. A parameter's offset is `#FS_<name>+k`, a local's is a plain `#2*slot`. The assembler already takes a forward constant in an expression (checked), so the body can declare locals anywhere. Slots are unique per function (a block's slots are not reused), so scopes only hide names.
- **Types.** One byte: base (`int`, `char`, `void`) plus pointer depth. Every expression carries a type for pointer scaling and for the size of a load or store (`char` is 1 byte, everything else 2). `sizeof` reads the type. Functions record their return type.
- **Lvalues are pending.** A name, `*e` or `e[i]` leaves an *lvalue* pending (local slot, or address in `MCAC`) and a consumer calls `rvalue()` to load it. This replaces the `exprstart` hack and gives assignment, compound assignment, `++`/`--` and `&` their target without re-parsing. `assign()` handles `=` and the nine compound operators and recurses on the right; `expr()` is `assign()` plus `rvalue()`; `commaexpr()` loops on `,`.
- **Memory lvalues** keep their address on the soft stack: `MCLDB`/`MCLDW` load through the address without popping, `MCSTB`/`MCSTW` store and pop, and a compound operator pushes the old value, runs the existing binary helper, then stores. A postfix `++`/`--` stores the new value and gives back `new - delta`, narrowed for `char`. Address-of a local is `MCFPADD` (frame pointer plus offset).
- **Pointer arithmetic** scales the integer operand by the pointee size (`MCDBL` for 2), `p - q` halves the byte difference (`MCHALF`), and `p[i]` is `*(p + i)`. **Comparisons with a pointer operand use unsigned helpers** (`MCULT` and friends), because the soft stack lives above `$8000` where signed compare would be wrong. `void*` can be passed and compared, not dereferenced or scaled.
- **Loops with a label stack.** `while`: top, test, jump-false to end, body, jump top. `do`: body, continue label, test, jump-true to top. `for`: init, test with a jump to the body, a step block that comes before the body in the output (`JMP` over it), then the body jumps back to the step. A fixed stack (8 deep) of break and continue labels serves `break` and `continue`; `switch` pushes a break label only.
- **`switch`.** The value is evaluated into a hidden local slot (so `continue` or `break` out of a case never leaves the soft stack unbalanced). The statement emits `JMP dispatch`, then each case body as it is parsed, then the dispatch: a compare chain over the recorded constants, a jump to `default` or the end. Case values are integer or character literals with an optional `-`, at most 32 per program nesting, and duplicates are errors. Fall-through is C's.
- **Comma only where C allows it**: statements, parentheses, `?:`'s middle, `for` clauses, conditions, `return`; not between call arguments.
- **ADR 0088** records the types, the pending-lvalue scheme, the constants for frame offsets, and the unsigned pointer compare.

## Risks / Trade-offs

- [`mcc` outgrows its image] → measure it after the parser changes; the pointer and statement code is the bulk. Table-drive the compound operators first if it is tight.
- [Pointers to locals dangle after return] → same as C; documented, not checked.
- [No arrays, so pointers mostly point at strings and locals] → deliberate; an array change can build on `p[i]` and `&`.
- [A new compare helper family] → eight unsigned and signed helpers share one routine each, tested by the scenarios.
