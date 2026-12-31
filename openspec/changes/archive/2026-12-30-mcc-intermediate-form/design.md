# Design

## Context

- `parse.c` calls some 40 functions `g_…` of `gen.c`, in the order in which a stack machine would work: push the left side, then the right side, then the operator. `gen.c` holds back a value or an operator (`pnd`, `lft`, `late`, `jlab`) until it knows what comes next. That is where the good code comes from (ADR 0203).
- The line between them leaks. `parse.c` looks at `pend` to fold constants and to find `x += 1`, names helpers (`MCADD`, `MCSEXT`), and writes data and labels to `outf`. `gen.c` reads the tables of names, types and variables.
- `mcc` is 89,701 bytes in segments, and has as many functions as it can compile. Its tables fill bank 2 and the RAM under the ROM.
- A program cannot start another and come back. Lines that it queues run only after the rest of the typed line, and the shell has 10 bytes free (ADR 0189).

## Goals / Non-Goals

**Goals:** a border that a second and a third processor can use; the algorithm of `gen.c` moved, not rewritten; every step ends with a compiler that builds itself.

**Non-Goals:** better 6502 code, a pass over whole functions, sizes chosen when `mcc` runs, floating point.

## Decisions

**The form is code for a stack machine, with types, in postfix order.** It is what `parse.c` says already, so `gen.c` can read it straight through with one operation at hand, as now. Postfix is also a tree written down: a half for the 68000 can build the tree of an expression from it and choose registers. Rejected: virtual registers, which need an allocator to get back to today's 6502 code; and trees in memory, which cost room in the first half and give the 6502 nothing yet.

**It says what C means, not how it is done.** For this, some operations are larger than those of a plain stack machine:

| Group | Operations |
| --- | --- |
| Values | constant, string, address of a global with an offset, of a function, of a local |
| Memory | load, store, copy of a struct, each with a type |
| Changes | set a target aside, fetch it, store to it; add a constant, before or after |
| Arithmetic | the operators, each with the type of its operands; convert from type to type |
| Choice | `&&`, `||` and `?:` with begin, middle and end, and not as jumps; test and branch; `switch` with its table |
| Calls | argument, call by name, call by pointer, return, each with types |
| Program | function, parameter, local (`register` or not), end of a block, label, line, data, string, include, pragma, end |

A type here is one of byte, word, long, each signed or not, pointer, or a block of n bytes. `?:` gives the types of both arms at its end, since the first is written before the second is known.

**It lives in a file, `.ir`, between two programs.** That gives each half its own 254 functions, tables and segments. The file is binary: one byte for the operation, then operands of a fixed shape, so reading it costs little. It starts with a version and the sizes, and ends with an end mark. Functions and globals are numbers that a record gives a name to. A tool in `crates/examples` prints it as text, for tests and for people. Rejected: a function at a time in memory, which leaves one program with all the limits; and text, which has to be scanned a second time.

**`mcc` starts `mcg65` with `SYSLOAD`.** A new routine in `sixsys.asm`, `six_chain(path, args)`, closes the files, puts the command line at `ARGBUF`, and copies a few bytes to `$D8` in zero page, which belongs to the program. They call `SYSLOAD`, whose loader is in the ROM, put back the stack pointer that the program began with, and jump to `ENTRY`. So the second half returns to the shell in place of the first, and its status is that of the command. The loader checks an image before it writes (ADR 0108), so `mcc` is still there when the file is missing. Rejected: lines in the shell's queue, which come too late in `mcc a.c && asm a.asm`; and a stage of its own in `cc`, which would leave `mcc` alone without a result.

**A program for each family of processors, an option within it.** The 65C02 differs from the 6502 in a few instructions at the places where `gen.c` writes them, so `mcg65` has `-65c02`. The 68000 shares nothing with it and would be `mcg68`.

**What goes where.**

| First half (`mcc`) | Second half (`mcg65`) | Both |
| --- | --- | --- |
| Lexer, parser, types, scopes, constants, warnings | Pending values, helpers, frames, zero page, segments, `finish` | Reading and writing records, bank access, progress |

- The first half folds constants before it writes them, so it holds back one constant.
- The second half gives out frame offsets and registers and so writes the `;@` comments of `-g`; the first half sends names and types.
- The first half refuses `&` on any variable declared `register`, as the spec says. The second reports what depends on the frame or a segment, with the line from the last line record.
- Strings go into the file, because loading the second half overwrites banks 2 and 3.

**Sizes are constants of the build,** in `src/mcc/sizes.c`: the size of `int`, of a pointer, and the alignment. Today they are assumed in `mkptr`, `pushsize`, `promote`, `convert`, `ccast`, the limits of `fits`, `addmember`, `binop` (a pointer or a difference as a word) and the tables of data. A test builds the first half with 4-byte pointers and even addresses and reads the form. An `int` keeps 16 bits on the 68000 too, so that programs behave the same; pointers get 32 there.

**The 65C02 uses:** `STZ`, `(zp)` without Y, and `BRA`. Only the assembler knows how far a jump goes, so `mcg65` writes `JRA`, which the host assembler makes a `BRA` within a page and else a `JMP`, as it does `JEQ` (ADR 0172). `INC A` and `DEC A` do not set the carry, which `gen.c` needs as bit 8 of a sum, and nothing that it writes uses the processor's stack for a register, so `PHX` and its like appear only in the rewritten library. The library stays 6502 code, which runs there. `crates/compare` takes the program from `mcc -65c02` and rewrites only the library.

**The move is checked by images.** Before the split, a test tool keeps the image of each example and benchmark under `target/`. After each step of the split the images must be the same, byte for byte. Label numbers may differ, so the assembly is not compared. An image that differs needs a reason and may not be larger or slower. This check goes when the split is done; the recorded limits of `speed.rs` stay.

**Order.** First the border inside one program (`gen.c` behind records that are handed over directly), then the file and the second program, then the 65C02. If the time to compile misses its limit after the second step, stop and ask.

## Risks / Trade-offs

- [Writing and reading the file takes too long] → a trial first (task 1.2) measures `six_chain` and the bytes of records of `xmas.c`. Before the split `mcc` takes 297.3 million cycles for `xmas.c`. Its 4,500 instructions come from some 30 KB of records; at about 150 cycles to write and read a byte, and 2.5 million for the second load, the file costs 2 to 3%. Measured afterwards: 8.2% for `xmas.c` in all, within the limit. The first half takes 80% of the time and its file has 22 KB. Against the cost stands that each half loads fewer segments; today each function that crosses segments copies up to 16 KB.
- [Small programs feel the second load] → `hello.c` takes 6.0 million cycles now, and its new number goes into `docs/mini-c.md`.
- [`$D8` or `ARGBUF` is changed by the loader] → the trial shows it; the shell's own code after `SYSEXEC` is the model.
- [A step leaves a compiler that cannot build itself] → `make tools` after each task that changes the compiler, and the old images are in git.
- [The form fits only the 6502 after all] → the test with other sizes, the same `.ir` for both processors, and the plan for the 68000, which goes through each operation.
- [Three places know the records] → one file, `src/mcc/ir.c`, has the operations and their shapes, and the printing tool reads its table from there.

## Migration Plan

Each group of tasks is a commit that passes the gates. To go back, revert it with its images: the sources and the images belong together. Roots of users get `mcg65` with the other tools; one that has the new `mcc` alone gets the message that names the file.
