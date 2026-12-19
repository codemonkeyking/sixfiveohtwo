# Proposal

## Why

mini-C can compute and choose (ADR 0087) but cannot repeat, update a variable in place, or use the pointer types it already has. Loops, `switch`, the assignment operators and pointers are what a program such as the compiler's own source needs next.

## What Changes

- **Assignment operators:** `+= -= *= /= %= &= |= ^= <<= >>=`, and prefix and postfix `++` and `--`.
- **Comma operator:** `a, b` evaluates both and yields `b`.
- **Pointer operators:** unary `*`, unary `&` (of locals, parameters, dereferences and indexed elements), `p[i]`, and `+`/`-` on pointers scaled by the size of what they point to, `p - q`, and unsigned pointer comparisons. `*p`, `p[i]`, `x` are assignment targets.
- **`sizeof`** of a type name or an expression, as a constant (`char` 1, `int` 2, any pointer 2).
- **Loops:** `while`, `do`/`while` and `for`, with `break` and `continue`.
- **`switch`:** `case` with constant integers, `default`, fall-through, and `break`.
- **Declarations anywhere:** a local may be declared in any block, with an initializer (`int i = 0;`), several to a line (`int a, *b;`), and in a `for` header. A name is visible to the end of its block.
- `while`, `for`, `do`, `switch`, `case`, `default`, `break`, `continue` and `sizeof` leave the unsupported list. Array declarations, `struct`, `goto`, `unsigned`, function pointers and initializer lists stay unsupported.
- No **BREAKING** change: programs that compiled before behave the same.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: the subset gains the operators, loops, `switch`, pointer use and block-scoped declarations, with their semantics.

## Impact

`examples/src/mcc/{lex,sym,gen,parse}.c`, `examples/lib/mcc/crt.asm`, new samples in `examples/mcc/`, `features/mini-c.feature`, `docs/mini-c.md`, ADR 0088 and the deck slides `examples` and `next`. `mcc` grows again, so its image size is checked. No Go code changes.
