# 88. Mini-C assignment operators, pointers, loops, and switch

Date: 2026-12-19

## Status

Accepted

## Context

Mini-C ([ADR 0087](0087-mini-c-operators-and-if.md)) could compute and branch but not repeat, update a variable in place, or use the pointer types it already had. Declarations had to come first because the prologue wrote the frame size before the body was read. The compiler's own source needs all of these.

## Decision

- **Types.** One byte: base (0 `int`, 1 `char`, 2 `void`) plus 4 for each `*`. Every expression carries one. It sets the size of a load or store (a `char` is one byte, everything else two), and the scale of pointer arithmetic.
- **Pending lvalues.** A name, `*e` or `e[i]` leaves an lvalue pending: a variable, or an address in `MCAC`. `rvalue()` loads it. `=`, the nine compound forms, `++` and `--` store through it, so the old "name followed by `=`" test in `primary` is gone. For a memory target the address waits on the soft stack under the value, and `MCSTB`/`MCSTW` pop it.
- **Frame offsets as constants.** A function ends with `FS_name = n`, and its prologue, epilogue and every parameter offset (`#FS_name+k`) use it, so a local may be declared anywhere. Slots are never reused, so a block only hides names. A hidden slot holds the value of a `switch`.
- **Pointers.** Unary `*` and `&`, `p[i]`, `p + n`, `n + p`, `p - n` and `p - q` scale by the size of what is pointed to. Pointer comparisons are unsigned (`MCULT` and kin), because the soft stack lives above `$8000`. `void*` can be passed and compared but not dereferenced or scaled. Pointers to locals dangle after the function returns, as in C.
- **Statements.** `while`, `do`/`while`, `for` (empty clauses allowed, a declaration in the header), `break`, `continue`, and `switch` with `case`, `default` and fall-through. A small stack of break and continue labels serves loops; a `switch` pushes a break label only, so `continue` inside one reaches the enclosing loop. A `switch` jumps over its body to a compare chain emitted after it, built from the case table.
- **Also in.** The comma operator (not between call arguments) and `sizeof` of a type or an expression. The operand of `sizeof` is parsed with code generation off, so it has no effect.
- **Helpers in `crt.asm`.** `MCFPADD`, `MCDBL`, `MCHALF`, `MCLOW`, `MCADDS`, `MCLDB`, `MCLDW`, `MCSTB`, `MCSTW`, `MCULT`, `MCUGT`, `MCULE`, `MCUGE`, all inside zero page `$C0`–`$CF`.
- **Limits.** 32 variables in view, 8 nested loops or switches, 4 nested switches, and 32 case labels at once.
- **Size.** The cc65 image of `mcc` grew from about 16,800 to 21,500 bytes, inside `$0800`–`$C800`.

## Consequences

- A program can loop, index, and pass addresses, which is most of what the compiler's own source uses.
- Dereferencing a pointer to a dead frame is not checked.
- Still missing: arrays, `struct`, globals, `goto`, `unsigned`, function pointers, initializer lists and a native assembler.
