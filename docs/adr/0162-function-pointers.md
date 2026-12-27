# 162. Function pointers in mini-C are two bytes, with stubs for segments

Date: 2026-12-26

## Status

Accepted

## Context

`mcc` had no function pointers, and its reader of declarators knew stars, a name and array lengths only. A program can also have functions in overlay segments ([ADR 0091](0091-mini-c-overlays.md), [ADR 0130](0130-segments-in-the-image-file.md)), which are called through `MCFAR` with the number of the segment.

## Decision

- **A pointer to a function is two bytes**, as every pointer. So it fits a `void*`, a struct member and a table, and nothing else in the compiler changes. Rejected: three bytes with the segment.
- **The address of `f` is `P_f`.** In a plain program `finish` defines it as `F_f`. In a program with segments it is a stub of 7 bytes in main memory that calls `f` through `MCFAR`. Only a function whose address is taken gets a stub.
- **The caller pushes the pointer below the arguments** and calls `MCCALP`, 17 bytes that `mcc` writes only into a program that needs them.
- **A function type holds how it is called**: the number and types of its parameters, in 10 bytes for each type in bank 2 at `$7360`. Arguments convert as in a direct call. `()` in a type checks and converts nothing, while a function defined with `()` takes no arguments, as before.
- **Declarators are read outward from the name** onto a small stack, and the type is built from its other end. Only a name at file scope that `(` follows directly opens a function, whose parameters are variables from then on.
- **Tags, typedefs and enum constants end with their block.** Their entries, and all types that the block made, are free again. That also gives long programs more room in the table of 160 types.

## Consequences

- 22 tests more of the c-testsuite pass, 146 of 174. What is left needs `float`, `long long`, C99, or library functions.
- A call through a pointer costs some 40 cycles more than a direct one.
- `mcc` grew by 5 KB. Its image is 77 KB, in 6 segments and main memory.
- Declaring a global again with another type is an error now. It was accepted silently.
