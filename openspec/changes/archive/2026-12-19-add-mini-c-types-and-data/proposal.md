# Proposal

## Why

mini-C ([ADR 0088](../../../docs/adr/0088-mini-c-loops-switch-and-pointers.md)) still stops at `unsupported:` for every other C keyword and has no arrays, globals, structs, casts or wider integers. Its own source uses all of them, so the compiler cannot yet compile itself or replace cc65.

## What Changes

- **Integer types:** `unsigned`, `signed`, `short`, `long` and `unsigned long` (32-bit), with C's usual conversions, unsigned `/ % >> < <= > >=`, and `%u`, `%ld`, `%lu`, `%x` in `printf`. `signed char` is a signed byte; `short` is `int`. `long long` stays unsupported.
- **Arrays:** `T a[N]`, `T a[]` with an initializer, multi-dimensional arrays, decay to a pointer, `sizeof a`, and array parameters.
- **Globals:** file-scope variables and arrays, zeroed at start, with constant initializers (numbers, strings, `&global`, `{...}` lists); local initializer lists.
- **struct and union:** tags, members, `.` and `->`, nested aggregates, `sizeof`, struct assignment and initializer lists. Struct by value as an argument or return value is rejected.
- **enum, typedef, casts:** `enum` constants, `typedef` names, `(type)e` casts.
- **Constant expressions** for array sizes, `case` labels, enum values and global initializers.
- **Keywords:** `static` (file-scope names and persistent locals), `extern`, and `goto` with labels work; `const`, `volatile`, `register` and `auto` are accepted and ignored. `float` and `double` are reported as unsupported.
- No **BREAKING** change: programs that compiled before behave the same, except `sizeof` and `printf` now cover the new types.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: the subset gains the types, aggregates, globals, constant expressions, keywords and `goto`; `sizeof`, pointer scaling and `case` labels generalize to them.

## Impact

`examples/src/mcc/{lex,sym,gen,parse}.c` plus new `const.c` and `types.c`, `examples/lib/mcc/{crt,stdio}.asm`, new samples in `examples/mcc/`, `features/mini-c.feature`, `docs/mini-c.md`, ADR 0089 and the deck slides. `mcc` grows a lot, so its image is measured against `$0800`–`$C800` and the one-pass design may need to split (design.md). Go code changes only if the assembler lacks a data directive the output needs.
