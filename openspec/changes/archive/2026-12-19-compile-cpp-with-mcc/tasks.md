## 1. memcmp

- [x] 1.1 Add `F_memcmp` to `examples/lib/mcc/string.asm` (unsigned bytes, signed 16-bit result, 0 for `n == 0`) and declare it in `string.h`.
- [x] 1.2 Add the `memcmp` scenario to `features/mini-c.feature` (first byte, later byte, high byte, `n == 0`).

## 2. cpp under mcc

- [x] 2.1 Probe `cpp bin/cpp.c > cpp.i` and `mcc cpp.i` after 1.1; if it reports anything, fix the compiler or `cpp.c` and add a scenario.
- [x] 2.2 Add the scenarios "Compile cpp" and "Same output as the cc65 build" to `features/mini-c-preprocessor.feature`, comparing both builds on `examples/mcc/macros.c` and on `mcc`'s own source (`bin/mcc.c` under `/stage`); `bin/cpp.c` is already in the compiler's file list.

## 3. Docs and gates

- [x] 3.1 ADR 0094 and its index entries, the string list and a "build cpp with mcc" note in `docs/mini-c.md`, the `glance` (94 ADRs) and `next` deck sources.
- [x] 3.2 Run `make test`, `make lint`, `make bdd` and `make c-testsuite`.
