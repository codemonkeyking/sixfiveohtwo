# 206. A mini-C compiler in two halves, with an intermediate form between them

Date: 2026-12-30

## Status

Accepted

## Context

`mcc` was one program with one pass: `parse.c` called `gen.c`, which wrote 6502 assembly at once ([ADR 0203](0203-faster-code-from-mini-c.md)). Code for another processor would have needed another compiler, because the parser named helpers of the 6502, folded constants in the generator's pending values, and laid out frames. `mcc` also had as many functions as it can compile, 254, and filled its tables, so it had no room for a second set of instructions ([ADR 0205](0205-a-comparison-of-processors.md)).

## Decision

- **The form is code for a stack machine, in postfix order, with a type for each operation.** That is what the parser said to the generator already, so the 6502 half reads it straight through and keeps its pending values. Postfix is also a tree written down, from which a half for the 68000 can choose registers. Virtual registers would need an allocator to get back to today's code, and trees in memory cost room.
- **It says what C means.** `a[i]`, `x += y`, `x++`, `&&`, `?:` and `switch` are operations of their own, because a processor does each in its own way. It has no instruction, register, frame offset or order of bytes. Numbers are written with their type.
- **It is a binary file, `.ir`, between two programs.** `mcc` reads C and writes it, and `mcg65` reads it and writes assembly. Each has its own 254 functions, tables and segments. The file begins with a version and the sizes of an `int`, a pointer and the alignment, and ends with a mark; `mcg65` refuses another version or a file that is cut off. `examples/src/mcc/ir.c` defines the records with their shapes. `six-ir` prints a file as text, and reads the shapes from there.
- **`mcc` starts `mcg65` in its own place**, with `six_chain`, a new function of `sixsys.h`. So `mcc a.c && asm a.asm` still works, and the status is that of the second half. Lines in the shell's queue would run too late for that. `mcc -i` stops at the form.
- **A processor is a second half, and its variants are options.** `-65c02` is an option of `mcg65`. With it, it stores zeros with `STZ`, follows pointers without Y where that would be 0, and writes `JRA`, which the host assembler makes a `BRA` when that is as fast as a `JMP`, so within a page. `cc` takes it with `-S` only: neither `asm` nor the machine has a 65C02.
- **The sizes of the processor are in one file, `sizes.c`.** An `int` has 16 bits everywhere, so that programs give the same results. A test builds the first half with pointers of 4 bytes and even addresses.
- **`&` is refused on every variable declared `register`**, also when it got no place in zero page, because only the second half knows that.

## Consequences

- The code for the 6502 is the same: 122 images of examples, tools, tests and benchmarks were compared before and after, byte for byte.
- Compiling takes longer: `xmas.c` 8% more cycles, and `hello.c` 14%, most of it for loading the second half. A test holds `xmas.c` to 10%.
- `mcc` has 58,780 bytes and `mcg65` 47,741, where `mcc` had 89,701. Both have room for functions again.
- Compiled code for the 65C02 is no slower or larger than with the rewriting of ADR 0205, which now changes only the library. The sieve with `register` takes 4% fewer cycles than before, and `strings` 9%.
- A root needs `/bin/mcg65` beside `/bin/mcc`. Without it `mcc` and the host name the missing file.
- The way to the 68000 is in [mcc-68000.md](../mcc-68000.md).
