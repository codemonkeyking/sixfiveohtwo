# Proposal

## Why

mini-C (ADR 0086) has only `+` and `-`, and no way to decide anything, so a program cannot choose between two paths. The rest of C's operators, and `if`/`else` with `?:`, are the smallest step that makes programs that compute and branch.

## What Changes

- Binary arithmetic `*`, `/`, `%`; bitwise `&`, `|`, `^`, `<<`, `>>`; unary `~` and `+`. All values stay 16-bit signed.
- Boolean: comparisons `==`, `!=`, `<`, `<=`, `>`, `>=`, logical `!`, and `&&`, `||` that skip the right side when the left decides. Every one yields `0` or `1`.
- The conditional expression `a ? b : c`.
- The statement `if (e) s` and `if (e) s else s`, with a block or one statement on each side.
- The lexer reads two-character operators. `if` and `else` leave the unsupported list; `while`, `for` and the rest stay unsupported.
- `crt.asm` gains multiply, divide, shift and compare helpers.
- No **BREAKING** change: programs that compiled before compile to the same behavior.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: the subset gains the operators, `?:` and `if`/`else`, with the semantics of each.

## Impact

`examples/src/mcc/{lex,parse,gen}.c` and `examples/lib/mcc/crt.asm`; `examples/mcc/` samples; `features/mini-c.feature`; `docs/mini-c.md`; ADR 0087; deck slides `examples` and `next`. `mcc` grows, so its image size is checked against the `$0800`–`$C800` budget. No Go code changes.
