# 89. Mini-C types, arrays, structs, and globals

Date: 2026-12-19

## Status

Accepted

## Context

Mini-C ([ADR 0088](0088-mini-c-loops-switch-and-pointers.md)) had `int`, `char` and pointers, locals only, and no way to name data that outlives a call. The compiler's own source needs `unsigned` and `long`, arrays, structs, globals, initializers, `enum`, `typedef` and casts before it can compile itself.

## Decision

- **A type table.** A type is a byte handle into a table of 48 entries (`types.c`): kind, size, signedness, target and element count, with pointers and arrays interned by target. `int`, `char` (unsigned), `void`, `unsigned`, `signed char`, `long` and `unsigned long` have fixed handles. The usual conversions (`char` promotes to `int`; `int` < `unsigned` < `long` < `unsigned long`) pick the helper, so the right division, shift and compare is used. `short` and `signed` are aliases; `long long`, `float` and `double` stop with `unsupported`.
- **Long values.** The low word of a `long` stays in `MCAC`; the high word is `MCHI`, an absolute variable, so zero page `$C0`–`$CF` does not grow. A `long` takes four bytes on the soft stack and in a frame. The helpers (`MCL*`, `MCLU*`) work on four bytes; 16-bit unsigned has `MCUDIV`, `MCUMOD` and `MCUSHR`.
- **Calls pass bytes.** `A` holds the total argument bytes, not their count, so `printf` finds its format at offset `A - 2` however wide the arguments are. `printf` gained `%u`, `%x`, `%ld`, `%lu` and `%lx`.
- **Declarators.** Stars, a name and constant array lengths; the first length may be empty when an initializer gives it. Locals and parameters are byte offsets; an array parameter becomes a pointer. Arrays decay to pointers; a struct is always handled by address.
- **Globals.** An initialized global is `.byte` data after the strings, labeled `GV_name`. A zeroed global gets an address after the program: `GV_name = MCEND+n`, defined after the `MCEND:` label because the assembler needs a label before a constant uses it. `crt.asm` clears `MCBSS` bytes from `MCEND` at every start. A program with more than about 40,000 bytes of globals stops with `program too large`. A `static` local is a global named `GV_function_name`; its initial data is jumped over inside the code.
- **Initializers.** One walker writes brace lists, string initializers and constant addresses (`&g`, an array name, a string) either to the output or to a buffer for a local aggregate, which then stores byte by byte. A local struct may also take another struct.
- **struct and union.** Tags, members at cumulative offsets (a union overlays), `.` and `->`, assignment through `MCCOPY`, and `sizeof`. A struct passed or returned by value is `unsupported: struct by value`; bit-fields and function pointers are also out.
- **enum, typedef, casts, constants.** Enum constants and typedef names are bookkeeping. `(type)e` converts after parsing the operand. A constant-expression evaluator over 32-bit values (`const.c`) serves array lengths, enum values, `case` labels and global initializers.
- **Keywords.** `const`, `volatile`, `register` and `auto` are accepted and ignored. `static` and `extern` set linkage; an `extern` that is never defined is reported at the end. `goto` and labels work within a function: a statement that starts with a name is read ahead for a `:`.
- **Size.** The cc65 image of `mcc` grew from about 21,500 to 35,973 bytes, inside `$0800`–`$C800` (47,104 bytes), so the compiler does not need to split into passes yet.

## Consequences

- The compiler's own source is within reach: what is left for self-hosting is function pointers, struct by value, `#define` and the preprocessor, and a native assembler.
- Every global costs program bytes (initialized) or start-up time (zeroed), and a program is capped near 40,000 bytes of globals.
- A frame is limited to 250 bytes, so a large local array must be global.
- The type table has 48 slots and the member table 40, which a larger program will hit.
