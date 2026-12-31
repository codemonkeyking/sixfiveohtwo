# 205. A comparison of processors, with a 65C02 that only a bus can ask for

Date: 2026-12-30

## Status

Accepted

## Context

`examples/mcc/bench` says how fast the 6502 is, but not how that compares with the processors that came after it: the 65C02, the 68000 and the 68030. The machine is an NMOS 6502 ([ADR 0048](0048-masswerk-nmos-cycles.md), [ADR 0057](0057-nmos-decimal-mode.md)) and stays one. `mcc` has no room for a second set of instructions: it has reached its limit of functions ([ADR 0203](0203-faster-code-from-mini-c.md)).

## Decision

- **`docs/processors.md` is the report, and the crate `compare` measures.** The numbers are in `crates/compare/numbers.tsv`. `make test` checks those that need no foreign tools, and `make compare` all of them.
- **The bus chooses the processor.** `Bus::CMOS` is a constant, false unless a bus says otherwise, and the table of opcodes is built from it. Only `FlatCmos` and the bus of `compare` set it. The NMOS processor has nothing to ask while it runs, and `Devices` cannot become a 65C02 by accident. Rejected: a field of `Core`, and a second crate with the same 151 rows.
- **It is WDC's 65C02 without `WAI` and `STP`**, which wait for a device or a reset. All else runs, the unused opcodes too.
- **The host assembler takes 65C02 code when `Options::cmos` is set.** `asm` in the machine does not.
- **Programs run in plain memory**, called directly. The host assembles what `mcc` wrote; a test finds the image equal to that of the machine's assembler. The bytes are the code that can be reached and the data that was read, so startup and printing do not count.
- **Compiled code for the 65C02 is rewritten**, by a pass over the assembly of the program and its library. It changes straight lines only, and only where a register or flag is written again before anything can need it.
- **Emulators and compilers of others stay outside**, as `ffmpeg` does ([ADR 0117](0117-record-video-with-ffmpeg.md)), and so do test data.
- **The 68000 and 68030 run in [yac68k](https://github.com/j3tm0t0/yac68k)** (MIT), which counts the clocks of both and models the caches of the 68030. `crates/compare/m68k/run.cpp` puts it into a program that `make compare` builds and runs as a process, so the workspace needs neither `unsafe` nor C++. It is our only C++ file. The project is young, so its commit is pinned, and tests hold its clocks beside those of the manuals. Rejected: emulators of our own, which would be far more work and less tested; Moira, whose timing of the 68030 is approximate; and Musashi, WinUAE and Hatari.
- **`m68k-elf-gcc` compiles for them**, with an `int` of 16 bits as `mcc` has, and without the tricks that would change the algorithm: no call of `memset`, and no table for a CRC. `make compare` looks for the tools first and says how to get those that are missing. The version is recorded, because another one gives other numbers.

## Consequences

- The 65C02 saves up to 3% of the cycles and 4% of the bytes of compiled code. An option of `mcc` for it is not worth its room. (Since [ADR 0206](0206-a-compiler-in-two-halves.md) there is room, and `mcc -65c02` writes this code.)
- By hand, the 6502 needs fewer cycles than the 68000 for work on bytes, and the 68000 is faster by its clock and by its multiplication. The report has the rest.
- The clocks of the 68000 are the same in Moira, for every program. Those of the 68030 are a model from its manual, and the report says how far to trust them.
- The 65C02 passes Klaus Dormann's test of its opcodes (`make functional`) and the 10,000 cases for each opcode of SingleStepTests (`make cmos-cases`, a gigabyte, so not in a gate). They differ in one opcode, the unused `$5C`: the [table of masswerk](https://www.masswerk.at/6502/6502_instruction_set.html) gives it 8 cycles, and the cases 4. We take 8.
- A change of `mcc` or its library that changes a number fails `make test` until `make compare WRITE=1` has recorded it.
- `make test` runs the tests of `compare` optimized and leaves them out of the coverage, as it does those of `examples`: they compile C in the machine.
