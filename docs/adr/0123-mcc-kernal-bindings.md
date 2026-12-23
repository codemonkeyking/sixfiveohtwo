# 123. The kernal from mini-C

Date: 2026-12-23

## Status

Accepted

## Context

`cc` in the machine could not build a program that draws or makes sound. The `<go65.h>` of `mcc` had four functions ([ADR 0090](0090-mini-c-self-hosting-groundwork.md)), and the register names of the cc65 header are macros, which `mcc` rejects and `cpp` did not read from a system header ([ADR 0093](0093-mini-c-preprocessor.md)). There is no linker, so what a header brings along is all in the program, and `mcc` and `cpp`, which include the header themselves, had fewer than 150 bytes free below the resident shell.

## Decision

- **`/lib/mcc/go65.h` has the prototypes of `include/go65.h`**, every `k_`, `mm_` and `go65_` function but `go65_sys`. A Go test compares the two, so they cannot drift.
- **Macros are in `/lib/mcc/name.def`.** At `#include <name.h>` `cpp` passes the line through and then reads that file, if there is one. `mcc` stays without `#define`, and a program with no macros still needs no `cpp`. The same test compares `go65.def` with the cc65 header, less the names that only `go65_sys` uses.
- **`go65.asm` is mostly tables.** `KBGO` copies the argument bytes from the soft stack to the places a table lists, loads A, X and Y, and calls the kernal. All 52 functions take 951 bytes, and a test keeps them below 1,500.
- **The tools include `<go65sys.h>`**, with `mm_stash`, `mm_fetch`, `go65_stat` and `go65_queue` alone, from cc65 and from `mcc`.
- **Static locals are named by number** (`GV_12`). `function_name` could reach 31 characters and overran a 16-byte buffer in `mcc`. Functions take up to 9 parameters.
- **A faster runtime.** Inline words, jumps on zero, adding or subtracting a byte, and multiplying by a small number take fewer cycles in `crt.asm`, for every program.

## Consequences

- `cc -o carols.img carols.c` builds the carols player, 16,367 bytes. Built that way it plays the same notes on the same ticks as the cc65 build.
- The first `mcc` build of `carols` needed up to 45,000 cycles for a tick of 17,050. `carols.h` now walks its parts through a pointer, tests for zero where it can, and has ordinary locals, which `#pragma static-locals` keeps static for cc65. The busiest tick measured takes about 16,800 cycles. `mcc` code for a timed loop has to be written with that in mind.
- `xmas.c` still needs cc65: it is about 8 KB too large for `mcc`, before the library, and past its limits on types and globals and `cpp`'s on macros.
- `go65.def` uses 125 of the 256 macros `cpp` holds.
