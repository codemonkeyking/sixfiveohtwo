# Proposal

## Why

The benchmarks of `mcc` say how fast the 6502 is, but not how that compares with what came after it. A measurement on the 65C02, the 68000 and the 68030 shows how much of the time and size of a program is due to the processor and how much to the compiler.

## What Changes

- `docs/processors.md`, a report on the same work on four processors: cycles, bytes, and time at clock rates that were usual. It says what each number assumes.
- A crate `compare` and `make compare`, which measure everything again and compare it with the recorded numbers.
- `crates/cpu` can also run as a 65C02 (WDC's, without `WAI` and `STP`). Only a bus that asks for it gets this table. The machine, its ROM and its tools stay NMOS.
- The host assembler takes the 65C02's instructions when its caller asks for them.
- Compiled code: the eight programs of `examples/mcc/bench`, through `mcc` for the 6502, the same code rewritten with 65C02 instructions, and `m68k-elf-gcc` for the 68000 and 68030.
- Code by hand: four of them (`sieve`, `crc`, `strings`, `matrix`) for the 6502, the 65C02 and the 68000.
- The 68000 and 68030 run in `yac68k`, an emulator by others (MIT) that counts cycles and models the caches of the 68030. It and the compiler are fetched or installed, never committed.
- It comes in three steps, each with its part of the report: the 65C02, the 68000, the 68030.

Not in this change: a 65C02 or 68000 machine, a code generator of `mcc` for either, floating point, and the 68030's memory manager.

## Capabilities

### New Capabilities

- `processor-comparison`: the measurement of the same programs on several processors, its report, and how it is repeated.
- `cmos-processor`: the 65C02 that programs of the host can run, with its instructions, cycles and decimal mode, and the assembler's instructions for it.

### Modified Capabilities

- `processor`: the rule that 65C02 extensions are not implemented is about the NMOS processor, which stays the default and the machine's.
- `opcode-coverage`: the same rule, with the same limit.
- `instruction-cycles`: the rule against extra cycles of the 65C02 is about the NMOS processor.

## Impact

- `crates/cpu` (a second table, `Bus`), `crates/assemble` (an option), new `crates/compare`, `Makefile`, `NOTICE`, `AGENTS.md` (list of crates), `docs/testing.md`, an ADR, and the slides `glance` and `next`.
- For `make compare` only: `m68k-elf-gcc` and `m68k-elf-binutils` (GPL, from Homebrew), a C++ compiler, and `yac68k` at a pinned commit. `make check` and CI need none of them.
- No change of the memory map, the ROM, the images in `examples/bin`, or `docs/hardware.md`.
