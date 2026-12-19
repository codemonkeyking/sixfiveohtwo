# 86. Mini-C compiler

Date: 2026-12-19

## Status

Accepted

## Context

C programs ran only through the host's cc65 ([ADR 0071](0071-cc65-c-programs.md)). The long-term goal is a compiler that runs on the 6502 inside the machine and can compile itself. That compiler has to fit in a 64 KiB machine, use the aux banks when it needs room, and may later split into passes. Its first output is 6502 assembly, which the shell already assembles, so there is no link step.

## Decision

- **`mcc` is a `/bin` program written in C**, built by cc65 for now, so the same source can compile itself once the subset grows to cover it. `examples/bin/mcc.c` includes `examples/src/mcc/{bank,lex,sym,gen,parse}.c`.
- **`mcc hello.c` writes `hello.asm`** next to the source. It writes `hello.asm.tmp` and renames it over `hello.asm` ([ADR 0085](0085-rename-syscall.md)) only after a clean compile; on an error it removes the temporary file and leaves `hello.asm` alone. The first error prints as `file:line: message`.
- **One pass.** A recursive-descent parser reads the source in 128-byte blocks and writes assembly as it goes. A later pass can take a token or intermediate file through the same temporary-file-and-rename handoff.
- **Aux bank 3 holds string literals** (through `mm_stash`/`mm_fetch`, 64 KiB at most), written after the code. Bank 3 is a hires page, so a picture left there is overwritten.
- **Subset:** functions with parameters; `int`, `char`, `void` and pointers; locals; assignment; `+`, `-` and unary `-`; calls; `return`; number, character and string literals; `#include`. Everything else is reported as `unsupported: name`.
- **Runtime convention.** Zero page `$C0`–`$CF`: the soft stack pointer (from `$D000` down), the frame pointer, the accumulator `MCAC` (value and return value), and temporaries. The caller pushes arguments left to right as 16-bit words, loads A with their count, JSRs `F_name`, and drops them. A function saves the frame pointer, reserves its locals, and leaves them with `MCLEAVE`.
- **The library lives in the root** at `/lib/mcc/`: `crt.asm` (startup at `$0800`, the stack, and the helpers), `stdio.asm` (`putchar`, `puts`, `printf` with `%d %s %c %%`) and the matching `stdio.h`. A program inside the machine can only read the root. `#include <stdio.h>` reads `/lib/mcc/stdio.h` and makes the output include `/lib/mcc/stdio.asm` once. The library defines its own kernal names instead of including `include/kernal.asm`, an exception to [ADR 0049](0049-documented-asm-includes.md), since the path to the repo's include directory depends on where the root is.
- **Root-absolute assembly includes.** In the OS shell, an `.include` that starts with `/` is resolved from the mounted root, cleaned so `/..` stays at `/`, and still checked as before. Other paths stay relative to the including file. Without a root (`go65 file.asm`) nothing changes.

## Consequences

- Hello world compiles in the machine and runs with `./hello.asm`; `mcc` and cc65 coexist until `mcc` can replace cc65.
- Any root that wants `mcc` needs `bin/mcc.c`, `src/mcc/` and `lib/mcc/` in it. `examples/` has them, so `make run` works.
- No control flow, arrays, structs, globals or `*` yet; those, a native assembler, and splitting into passes come in later changes.
- Absolute `.include "/path"` lines in assembly run from the OS shell changed meaning from host paths to root paths. Tests that relied on host paths were changed to relative ones.
