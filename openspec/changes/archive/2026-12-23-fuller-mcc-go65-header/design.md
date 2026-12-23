# Design

## Context

See proposal.md for motivation. What shapes the approach:

- `mcc` rejects `#define`, and `cpp` passes `#include <name.h>` through unread (ADR 0093), so a macro in a system header has nowhere to go today.
- There is no linker. Including a header puts its whole `.asm` in the program.
- The cc65 build of `mcc` has 29 bytes free below `$BB00`, measured after the register-address fix.
- `mcc` allows 210 functions, prototypes included. Its own source has 127, before the library's.
- `cpp` holds 256 macros. `go65.h` has 146 and `carols.h` 52. `mcc`'s source would also have to fit beside the 146.
- Measured with library stubs: `carols` is 15,189 bytes; a program may use 45,312.

## Goals / Non-Goals

**Goals:** one C source that both compilers accept; no cost to programs that do not include `<go65.h>`.

**Non-Goals:** building `xmas.c`; a linker or dead-code removal; larger `mcc` tables; the console and directory functions of the cc65 runtime (`cputs`, `go65_sys`).

## Decisions

1. **Macros in a `.def` file that `cpp` reads.** `/lib/mcc/go65.h` keeps only prototypes, so `mcc hello.c` without `cpp` still works. Alternatives: teaching `mcc` to skip `#define` costs bytes it does not have, and having `cpp` inline the whole header would lose the `#include` line that makes `mcc` add `go65.asm`.
2. **`go65.def` is checked against `include/go65.h`, not generated.** A Go test compares names and values, and does the same for the prototypes, so the two cannot drift. A build step would have to run before the root is mounted.
3. **One `go65.asm`, at most 1,500 bytes.** Most functions move arguments from the soft stack to zero page and call the kernal, so a shared helper that copies `n` argument bytes to listed slots replaces a wrapper each. A `.asm` per family would need a header per family, which cc65 sources do not have.
4. **`<go65sys.h>` for the tools.** It is the present four-function header under a new name, with a cc65 twin in `include/`. Without it, `mcc`'s self-build would carry 1.5 KB it never calls and go near 210 functions.
5. **Nine parameters, not more.** The parameter count has four bits, so only the table grows, by one byte.
6. **Long static-local names.** The definition prints the whole name and later uses print a name cut to 20 characters. Prefer a number in the label (`GV_12`-style) for static locals over a longer record, which costs bank space for every global.

## Risks / Trade-offs

- [`mcc` outgrows its 29 free bytes] → Do the `mcc` tasks first and measure after each. Merge repeated code as the register-address fix did. If it still does not fit, lower `MAXCASE` or `IBUFSZ`, never a limit the spec states.
- [`cpp` built by `mcc` outgrows its space] → The existing scenario that runs that build catches it.
- [`carols` built by `mcc` is too slow for a tick] → The same-ticks test catches it. Speed up the player's inner loop in C, for both compilers.
- [256 macros leaves 58 for a program with `carols.h`] → Enough for `carols`. Document it; a larger table is part of any later `xmas` change.
