# 94. mcc compiles cpp

Date: 2026-12-20

## Status

Accepted

## Context

After ADR 0093, `cpp` was the one part of the mini-C toolchain still built by cc65: `mcc` compiled its own source (ADR 0091), `cpp` it did not. A probe compiled `bin/cpp.c` with `mcc` through `cpp` and found one gap, the library had no `memcmp`, which `cpp` uses to compare a macro's old and new definition.

## Decision

- **`memcmp` in `string.asm`.** `memcmp(a, b, n)` is assembly beside `memcpy` and `memset`. It returns the difference of the first pair of bytes that differ, compared as unsigned (so -255 to 255 in a 16-bit `int`), or 0 when all `n` match, `n == 0` included. `<string.h>` declares it.
- **No other change.** `cpp.c` and the compiler compile `bin/cpp.c` as they are. The result is about 31 KB (an estimated 29.7 KB of code and 1.7 KB of data), so it needs no overlays.
- **Built by the operator.** `cpp bin/cpp.c > bin/cpp.i` and `mcc bin/cpp.i` write `bin/cpp.asm` (`cpp.c` uses macros, so the first build still needs the cc65 `cpp`). The shell looks for `/bin/name`, then `/bin/name.asm`, then `/bin/name.c`, so after that `cpp` runs the native build, and nothing in the shell changes.
- **Same text as the cc65 build.** A scenario preprocesses `macros.c` and `mcc`'s own source (77,296 bytes) with the cc65 build, then with the native one, and the two outputs must be the same files. The c-testsuite runner keeps using the cc65 `cpp`.

## Consequences

- `mcc` and `cpp` can both be built inside the machine from a copy of the other's output; only the first `mcc` and the first `cpp` need cc65. Dropping cc65 from that first step needs a bootstrap image and is a later change.
- `cpp` is now a second large program in the mini-C subset, so a compiler regression shows up in its output as well as in `mcc`'s self-compile.
- `memcmp` uses unsigned order, as C89 says (`memcmp` compares as `unsigned char`), which differs from `strcmp` here only for bytes above 127.
