# Proposal

## Why

`mcc` reads C and writes 6502 assembly in the same step, so it can serve no other processor, and it cannot grow: it has reached its own limit of 254 functions. A form between the two halves gives each room, lets a second processor in, and is the ground for better code later.

## What Changes

- `mcc` becomes two programs. `mcc` reads C and writes an intermediate form to a file; `mcg65` turns that into assembly. `mcc` starts `mcg65` itself, so `mcc hello.c` still leaves `hello.asm`, and `cc`, `run` and `make` work as before.
- `mcc -i` stops at the intermediate form.
- The code for the 6502 stays as fast and as small as now. Compiling `xmas.c` takes at most 10% more cycles.
- `mcc -65c02` and `cc -S -65c02` write code for the 65C02. The host assembles it for `docs/processors.md`; the machine and its `asm` stay with the 6502.
- The first half takes the sizes of `int` and of a pointer, and how members are aligned, from one place, and says nothing about the order of bytes.
- A plan for the 68000, `docs/mcc-68000.md`, says what a third half would need. No code for it.

Out of scope: code for the 68000, an assembler for the 65C02 in the machine, a library in C or for the 65C02 (the present one runs there as it is), and new optimizations of 6502 code.

## Capabilities

### New Capabilities

- `mini-c-targets`: the intermediate form between the halves of the compiler, the processors that code is written for, and what each half may know.

### Modified Capabilities

- `mini-c`: the compiler that compiles itself is two programs.
- `c-toolchain`: `examples/bin` holds the image of `mcg65` too, and a missing one is named.
- `cc-driver`: `-65c02`, with `-S` only.
- `native-run`: the machine builds C only when `mcg65` is there too.

## Impact

- `examples/bin/mcc.c`, new `examples/bin/mcg65.c`, `examples/src/mcc/` (a part for each half and one for both), `examples/src/lib/sixsys.asm` and `sixsys.h` (start another program), `examples/bin/cc.c`, all tool images
- Lists of the tools in `crates/{cc,osfs,bundle,examples,features,testroot}`; `crates/compare` takes the 65C02 code from `mcc`
- `docs/mini-c.md`, `docs/c.md`, `docs/processors.md`, `AGENTS.md`, an ADR, the slides `glance`, `next` and `examples`
- No change to the ROM, the shell, the memory map or the language, and no new dependency
- `compare-processors` is complete but not archived; archive it first, as this change alters its numbers
