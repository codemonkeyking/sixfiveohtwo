# Design

## Context

- The shell compiles `.c` files on the host with cc65 (ADR 0071) and assembles `.asm` files on the host, with `.include` relative to the file (`internal/osfs.assembleFile`). Absolute include paths are host paths today, and anything outside the root or `include/` is refused.
- A C program runs in `$0800`–`$CFFF` with its stack at `$C800`–`$CFFF` and zero page `$C0`–`$FF`. It reaches files through stdio over the syscalls, and aux banks through `go65.h`'s `mm_stash`/`mm_fetch`.
- In text mode, banks 2 and 3 (the hires pages) are not shown. vi already keeps its buffer in bank 3.

## Goals / Non-Goals

**Goals:** a native compiler whose own source stays inside the subset it will grow to accept; a calling convention and runtime that later features can build on.

**Non-Goals:**
- Control flow, arrays, structs, globals, `*`/`&`, multiply and divide, and the preprocessor beyond `#include`. Each is a later change on the way to self-hosting.
- A native assembler or linker: the host assembler stays.
- Optimization.
- Changing the cc65 path (`./x.c`).

## Decisions

- **Written in C for cc65, aimed at itself.** `examples/bin/mcc.c` is the driver and `#include`s `examples/src/mcc/{lex,sym,gen,parse,bank}.c`, since the cc65 build compiles one file. Only `bank.c` uses `go65.h`, so a later mini-C only needs those calls. No floats, `goto` or cc65 extensions.
- **One pass for now, with a seam for more.** A Small-C style recursive descent parser emits code as it parses, and the source is read with `fgetc`, never whole. When the compiler outgrows memory, the parser can write a token or IR file for a second `/bin` pass, with the same temporary-file-and-rename handoff; nothing here prevents that. A pass split now would only add cost.
- **Commit by rename.** Code is written straight to `file.asm.tmp` as it is generated. After a clean compile, C `rename()` moves it over `file.asm`; it goes through `SYSRENAME`, the syscall behind the shell's `mv`, which replaces an existing file (ADR 0085). On an error the temporary file is removed, so `file.asm` is untouched. Output size is then limited by the disk, not by memory. Before the rename syscall existed, the alternative was a bank-2 output buffer.
- **An aux bank for literals.** String literals are pooled in bank 3, through `mm_stash`/`mm_fetch`, and written after the code, so the pool takes no main memory. It is limited to 64 KiB, and running past that is an error.
- **Runtime convention.** In zero page, `SP` is `$C0`/`$C1` (soft stack, from `$D000` down), `FP` is `$C2`/`$C3`, `ACC` is `$C4`/`$C5` (the 16-bit primary register and the return value), and `$C6`–`$CF` are temporaries. The caller pushes arguments left to right as 16-bit words, loads A with their count, JSRs, and drops them afterwards. The callee saves FP, sets it to SP and reserves its locals. Parameters sit above FP and locals below. Varargs work because the count in A lets `printf` find its format above the other arguments.
- **Code shape.** Expressions use a stack: the left operand is pushed and the right one is in ACC. `char` values widen to 16 bits and are stored as one byte. Labels are `F_name` for functions, `L<n>` for branches and `S<n>` for literals, so they cannot clash with kernal names.
- **Library in the root.** Mini-C runs inside the machine, so it can only read the root. `/lib/mcc/stdio.h` holds prototypes in the subset. `stdio.asm` and `crt.asm` (startup at `$0800`: set SP, `JSR F_main`, RTS) are included by the output with `.include "/lib/mcc/..."`. They define their own kernal names (`KCOUT = $FDED`), because a relative path to `include/kernal.asm` depends on where the root is. ADR 0086 records this exception to ADR 0049.
- **Root-absolute includes.** `assemble.AssembleChecked` takes a root directory. A path starting with `/` is cleaned with `path.Clean`, so `/..` stays at `/`, then joined to the root and checked by `includeAllowed` as now. Callers with no root keep the old behavior.
- **ADR 0086** records the compiler, the convention, the bank use and the include rule.

## Risks / Trade-offs

- Stack-machine code is slow and large; that is acceptable until an optimizer exists.
- Bank 3 is overwritten while mcc runs, so a hires page-2 picture left there by a program is lost.
- A file named `file.asm.tmp` beside the source is overwritten.
- A root without `/lib/mcc` cannot use `<stdio.h>`; the error names the header.
- mcc is a cc65 program, so the shell recompiles it with cc65 when it changes (cached by ADR 0078).
