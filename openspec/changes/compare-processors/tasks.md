# Tasks

Each task writes its failing test before the code (AGENTS.md).

## 1. The 65C02 in `crates/cpu`

- [x] 1.1 Add the constant to `Bus` and the bus `FlatCmos`, which first has the NMOS table; tests show that `Flat` still has 151 opcodes and refuses `$64`, and that `make functional` gives the same steps and cycles as before
- [x] 1.2 Add the 27 new opcodes of the 65C02 (`BRA`, `PHX`, `PHY`, `PLX`, `PLY`, `STZ`, `TRB`, `TSB`, `INC A`, `DEC A`, more modes of `BIT`, `JMP (abs,X)`, `(zp)`) in `cmos.rs`, with tests of flags, wraps and cycles
- [x] 1.3 Add `RMB`, `SMB`, `BBR`, `BBS` and the opcodes that do nothing; a test counts 254 opcodes and finds `$CB` and `$DB` refused with the processor unchanged
- [x] 1.4 Change decimal mode, `JMP` indirect, D in interrupts, and the cycles of shifts with abs,X; tests hold each beside the NMOS result
- [x] 1.5 Let `make functional` fetch `65C02_extended_opcodes_test.bin`, ignore it in git, and add its test, which stops at `$24F1`; add it to `NOTICE`
- [x] 1.6 Run each opcode against `wdc65c02/v1` of SingleStepTests at the pinned commit, in a test that is skipped without the data; registers, memory and the number of cycles agree, or the difference is written into the ADR

## 2. The host assembler for the 65C02

- [x] 2.1 Add the choice of processor to `Options` and the opcodes in a table of their own; tests give the bytes of each new instruction, the old refusal without the choice, and the unchanged comparison with `optab.c`

## 3. Step one: the report for the 6502 and the 65C02

- [x] 3.1 Create `crates/compare`, which has `mcc` write the assembly of a benchmark in the machine and assembles it on the host; a test finds the image byte for byte equal to that of the machine's `asm`
- [x] 3.2 Run `run` in plain memory and measure cycles and bytes as the design says; a test checks the eight results, and that the cycles are within 1% of those in `speed.rs`, with and without `register`
- [x] 3.3 Add the rewriting pass, with a test for each pattern and for each reason to leave code alone; all eight programs keep their results on `FlatCmos` and none gets slower or larger
- [x] 3.4 Write `sieve`, `crc`, `strings` and `matrix` by hand for the 6502 and the 65C02 in `crates/compare/asm/`; tests check their results
- [x] 3.5 Record the numbers of both processors in one table, and let `make test` check them; a changed number makes the test fail with the program, the processor and both numbers
- [x] 3.6 Write `docs/processors.md` with the tables between markers, the assumptions, the clock rates with sources, and what the numbers say; a test compares its tables with the recorded numbers
- [x] 3.7 Write the ADR (the next free number; the bus that chooses the processor, tools of others outside, the C++ runner, the rewriting) and its line in the index; add the crate and the ADR to `AGENTS.md`; `make lint` passes

## 4. Step two: the 68000

- [x] 4.1 Add `run.cpp` and the target that fetches `yac68k` at `7bf618e` into `target/compare/` and compiles both; a short program with cycles taken from the manual of the 68000 gives those cycles. If this fails, stop and ask the user
- [x] 4.2 Let `make compare` look for `m68k-elf-gcc`, `m68k-elf-as` and a C++ compiler first; a test with an empty `PATH` finds the message that names the tool and how to install it
- [x] 4.3 Compile the eight benchmarks with `-Os` and `-O2` as the design says and check their results; one row without `-mshort`
- [x] 4.4 Write the four programs by hand for the 68000 and check their results
- [x] 4.5 Measure one program in Moira too, by hand, and write into the report whether the cycles agree
- [x] 4.6 Record the numbers, add the 68000 to the report and to `make compare`, and `yac68k`, `gcc` and binutils to `NOTICE`; `make compare` passes, and `make test` passes with a `PATH` without the tools

## 5. Step three: the 68030

- [x] 5.1 Let the runner choose the 68030, its caches and the clocks of a bus cycle; a loop with cycles known from section 11 of the manual gives them with caches on and off
- [x] 5.2 Measure the compiled programs (`-m68030`) and those by hand in the four settings, with `matrix` by hand also with scaled indexes; all results agree
- [x] 5.3 Record the numbers and add the 68030 to the report, with what the clocks are and are not; `make compare` passes

## 6. Together

- [x] 6.1 Describe `make compare` in `docs/testing.md` and `make help`, and link the report from `README.md` and `docs/mini-c.md`; the commands in the text run as written
- [x] 6.2 Update the slides `glance` (number of ADRs) and `next`, and publish them; the published slides show the change
- [x] 6.3 `make check`, `make functional` and `make compare` pass
