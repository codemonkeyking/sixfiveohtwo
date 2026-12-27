# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 1, `?:` with two types | Small | A program gets a wrong value |
| 2 | item 2, random tests of `mcc` | Small | They found item 1, and would guard items 4 and 5 |
| 3 | item 3, pack the ROM | Medium | Asked for by the owner; the ROM has 829 bytes free, so nothing waits for it |
| 4 | item 4, declarations that `mcc` refuses | Medium | 18 tests of the skip list, without new code to generate |
| 5 | item 5, function pointers | Medium | 8 tests of the skip list; after item 4, which changes the same declarators |
| 6 | item 6, faster passes of `xmas` | Medium | The show drops frames; the music keeps its time |
| 7 | item 7, faster builds | Medium | Every first run waits for them |
| 8 | item 8, specs that name old addresses | Small | No behavior changes |
| 9 | item 9, a shorter `AGENTS.md` | Small | It costs every session some 7,500 bytes |
| 10 | item 10, macOS in CI | Small | A break shows only on the owner's Mac |
| 11 | item 11, the first run keeps its redirect | Medium | The shell has 39 and 13 bytes free, so room comes first |
| 12 | item 12, C library functions | Medium | No example needs them yet |

## Items

Items 1, 2 and 4 to 12 are from the review of 2026-12-26, which came after ADR 0161.

1. **`?:` with two types.** In `a ? b : c` `mcc` gives the result the type of `c` and leaves `b` as it is. With `char v = 1`, `v ? 65536L : v` is 0, and `v ? 2147483647L : v` is 65535. Both arms have to be converted to their common type, as the operators do it in `binop`. The second arm is not known when the first is written, so `cond` in `examples/src/mcc/parse.c` has to add the conversion after a jump, or widen in a tail of its own.
2. **Random tests of `mcc`.** A generator of expressions with known values found item 1 and a crash (`mcc-nesting`) in its first 24 programs, while the c-testsuite and all examples passed. 1,350 expressions without `?:` were right. Keep one in `crates/examples` with a fixed seed: all integer types, locals, casts, every operator, 16-bit `int`. It could also compare the two assemblers on random lines.
3. **Pack the ROM.** "look for packing routines - routines that end the same way can be shared to reduce the usage of ROM". A first count over the four sources: 27 endings (up to `RTS` or `JMP`) repeat another one, which a jump into the other saves about 50 bytes on; 21 sequences inside routines occur 2 to 8 times, and as subroutines would save about 180. Both only count text that is the same, so a look at routines that differ in one operand or in their order should find more. `JSR x`, `RTS` in place of `JMP x` does not occur any more. Leave alone what runs often, such as CHROUT, HPLOT and the sprite entries, as a call costs 12 cycles. Entries keep their addresses, `make tools` builds the image, and the free-ROM test in `crates/rom` records the gain. The same can be done for `/bin/sh`, which has 39 and 13 bytes free.
4. **Declarations that `mcc` refuses.** From `features/c-testsuite.skip`: string literals side by side (3), a tentative definition repeated (3), a `typedef` of an anonymous struct (4), a struct tag declared again in an inner block (2), `extern` without a definition, a function and a variable in one declaration, a label named like a typedef, a pointer to an array, and names of more than 15 characters (2).
5. **Function pointers.** 8 tests of the skip list. Calls are `JSR F_name` or, over segments, `JSR MCFAR` with the name behind it; a pointer needs an indirect call, and its segment in an overlay program.
6. **Faster passes of `xmas`.** During the songs 23% of the passes take more than a tick of 17,050 cycles, and one tick in 60 is lost to the picture. Those that turn the sky or move the smoke take 18,000 cycles on average, the others 12,000, so moving work from one kind to the other may be enough. Turning two stars at a time in place of three brought most back but made the sky turn in 60 minutes, and the spec allows 30 to 45.
7. **Faster builds.** The first run of `hello.c` takes 1 second and that of `xmas` 9, nearly all of it in `asm`: 332 of the 343 million cycles for `hello.c`. A third of that reads lines, most of them comments of `crt.asm` and `stdio.asm`. Ideas: a library without comments that `make tools` writes, only the library functions that a program uses, or symbols of the library kept between builds.
8. **Specs that name old addresses.** Up to 12 specs still put the I/O page at `$D0xx`, where it was before ADR 0105 (`aux-banks`, `firmware-rom`, `memory-manager`, `real-time-clock` and others), some have programs at `$0800`, and 5 have `TBD` for a purpose. An agent that plans from them starts wrong. Check the rest of each against the code while there.
9. **A shorter `AGENTS.md`.** The list "Current records" links all 161 ADRs, 7,500 of its 18,900 bytes, and every session reads it. `docs/adr/README.md` has the same list with titles. A pointer to it, and to the few records that matter for most changes, would do.
10. **macOS in CI.** The workflow runs on Linux only, so `crates/window/src/dock.rs`, the speaker on CoreAudio and `make dmg` are built nowhere but on the owner's Mac. A job that builds and lints on macOS would catch a break. The workflow also names its actions by tag (`actions/checkout@v7`), which their owner can move; a commit hash cannot be.
11. **The first run keeps its redirect.** In native mode a program that is not built yet, or whose source is newer, loses its pipe or redirect (ADR 0100); from the second run on it keeps them (ADR 0159). The shell could queue the build and then the line as it was typed.
12. **C library functions.** Gone with cc65 or never there: `fgets`, `fgetc`, `stdin` as a stream, `strncpy`, `strncmp`, `atoi`, `malloc` and `free`. The c-testsuite wants `calloc`, `strncpy` and `fgetc`.
