## Why

`cpp` is the only part of the mini-C toolchain that still needs cc65 (ADR 0093): `mcc` compiles its own source (ADR 0091), `cpp` does not yet. A probe shows the gap is one library function. `mcc` compiles `bin/cpp.c` once `memcmp` exists, the result is about 31 KB with no overlays, and on `mcc`'s own source (77,296 bytes of output) it writes the same bytes as the cc65-built `cpp`. With it, `cpp bin/cpp.c > bin/cpp.i` and `mcc bin/cpp.i` write `bin/cpp.asm`, and the shell, which looks for `/bin/name.asm` before `/bin/name.c`, then runs the native preprocessor.

## What Changes

- Add `memcmp(a, b, n)` to `<string.h>` (`string.asm`), with its C89 result: negative, zero or positive by the first differing byte, compared as unsigned.
- `mcc` MUST compile `bin/cpp.c` (through `cpp`, as it uses macros), and the compiled `cpp` MUST write the same text as the cc65-built one.
- No change to `cpp.c` or the compiler is expected; if a probe in the apply step finds one, it is part of this change.
- Docs: the string list in `docs/mini-c.md`, the preprocessor section (how to build it natively), and ADR 0094.

## Capabilities

### New Capabilities

### Modified Capabilities

- `mini-c`: `<string.h>` also declares `memcmp`.
- `mini-c-preprocessor`: `cpp` is compilable by `mcc`.

## Impact

- `examples/lib/mcc/string.asm` and `string.h`, `features/` (two scenarios), `docs/mini-c.md`, `docs/adr/`.
- A deck refresh of `glance` and `next`.
- Not changed: the shell, the c-testsuite runner (it keeps running the cc65 build of `cpp`), and `mcc`'s own build, which stays cc65 until a later change.
