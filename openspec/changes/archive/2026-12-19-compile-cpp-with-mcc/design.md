## Context

A probe (scratch, not committed) ran `cpp bin/cpp.c > cpp.i` and `mcc cpp.i`. The only error was `call to undeclared function memcmp`, used by `define` to compare a macro's old and new record. With a local `memcmp` added, `mcc` compiled it to 182,876 bytes of assembly, an estimated 29,702 bytes of code and 1,708 of data, so it fits the 47,104-byte image without `-overlay`. That build preprocessed `p1.c` (macros, conditionals) and `mcc`'s own source through the `cpp` of ADR 0093 (77,296 bytes) to identical bytes.

## Decisions

- **`memcmp` in assembly, beside `memcpy` and `memset`.** `F_memcmp` uses the same argument helpers (`MCSG0` to `MCSG2`), walks the two buffers, and returns the first difference of unsigned bytes as a signed 16-bit value (the result is in -255..255, so it fits an `int`), or 0 when all `n` bytes match, including `n == 0`. `string.h` declares `int memcmp(void* a, void* b, unsigned n);`.
- **No `cpp.c` change.** The source is already in the subset. If the apply step finds a difference in output between the two builds, the fix goes in whichever program is wrong and is added as a scenario.
- **The native `cpp` is a file the operator builds.** `cpp bin/cpp.c > bin/cpp.i` and `mcc bin/cpp.i` write `bin/cpp.asm` (the first build needs the cc65 `cpp`); the shell's lookup (`/bin/name`, `/bin/name.asm`, `/bin/name.c`) then runs it instead of compiling `cpp.c` with cc65. Nothing in the shell changes, and nothing is committed.
- **Tests keep the cc65 `cpp`.** The c-testsuite runner and the earlier scenarios are unchanged; the new scenarios run the native build as `./bin/cpp.asm` and compare.

## Risks

- A `memcmp` bug would show up first as a "redefined" error in `cpp`, since `define` uses it. The `memcmp` scenario covers a difference in the first byte, a later byte, a high byte (`0xFF` against `a`, to pin unsigned order) and `n == 0`.
- Compiling `cpp.c` takes the 6502 a long time, about as long as the `mcc` self-compile; the scenario budgets for it.

## Non-goals

- Building `mcc` itself without cc65 (it needs a first stage), and making the shell prefer a native `cpp`.
