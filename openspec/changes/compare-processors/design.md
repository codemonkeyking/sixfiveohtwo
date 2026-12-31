# Design

## Context

- `crates/cpu` builds its table of opcodes once for each type of bus (`Cpu::<B>::TABLE`). The machine's bus is `Devices`; `Flat` is plain memory.
- `speed.rs` measures the eight programs of `examples/mcc/bench` in the machine, as images with `printf` and startup. One run is half the difference between three runs and one.
- `mcc` writes assembly that includes the library of `/lib/mcc`. `mcc` has reached its limit of 254 functions (ADR 0203).
- An `int` of `mcc` has 16 bits, a plain `char` is unsigned.
- The sieve by hand of ADR 0203 (138,812 cycles) is not in the repository, only its number.

Looked at on 2026-12-30:

| What | License | Finding |
| --- | --- | --- |
| [yac68k](https://github.com/j3tm0t0/yac68k) at `7bf618e` (1.5) | MIT | 68000: its readme says all 317,500 SingleStepTests pass, cycles included. 68030: caches exact by the manual, clocks a model of section 11 of the manual; close to nine sequences measured on one real computer. The repository is a week old and has one author |
| [Moira](https://dirkwhoffmann.github.io/Moira/docs/Overview/About.html) | MIT | 68000 cycle-exact; timing from the 68020 on "approximated" |
| `m68k-elf-gcc` 16.2.0, `m68k-elf-binutils` 2.47 (Homebrew) | GPL 3 | Not installed here; bottles exist |
| vbcc and vasm | Not open source, commercial use limited | Not needed |
| [Klaus Dormann's 65C02 test](https://github.com/Klaus2m5/6502_65C02_functional_tests) | GPL 3 | Built with the Rockwell and WDC opcodes, so it needs `RMB`, `BBR` and so on |
| [SingleStepTests/65x02](https://github.com/SingleStepTests/65x02) at `2f6980a` | MIT | `wdc65c02/v1` has cycles. Its 10,000 cases each for `$1E` and `$FE` confirm 6 or 7 for `ASL abs,X` and always 7 for `INC abs,X` |

## Goals / Non-Goals

**Goals:** numbers that anyone can repeat; no cost and no risk for the machine; each step useful without the next.

**Non-Goals:** the best possible code for each processor; a ranking of compilers; whole computers with their video and wait states.

## Decisions

**1. The bus chooses the processor.** `Bus` gets a constant `CMOS`, false by default, and the table is built from it. A new bus `FlatCmos` sets it. The choice is made when the program is compiled, so the NMOS path keeps its speed, and `Devices` cannot become a 65C02 by accident. The 65C02's rows go into a file of their own, `cmos.rs`; rows that differ replace those of the NMOS table explicitly, and a duplicate still does not compile. Rejected: a field of `Core` that every `ADC` would ask, and a second crate that repeats 151 rows.

**2. Emulators of others for the 68000 and 68030.** Writing two processors, one with caches and overlapping instructions, would be far more work than the question is worth, and its cycles would be less tested. `yac68k` has both, under MIT, in C++ that needs no build system. Moira checks the 68000's cycles once by hand, for the report. Rejected: Moira alone (no real 68030 timing), Musashi (whole instructions only), and WinUAE or Hatari (GPL, and whole computers around the processor).

**3. A runner of our own as a process.** `crates/compare/m68k/run.cpp`, some 100 lines, gives `yac68k` flat memory, loads a binary, runs it and prints result and cycles. `make compare` compiles it into `target/compare/`. A process needs no `unsafe` and no C++ in the build of the workspace. It is the only C++ file, and the ADR says why. The commit is pinned, because the project is young.

**4. All programs run in plain memory.** `compare` calls `run` directly, without the shell, the ROM or a printed result, on `Flat`, `FlatCmos` or the runner. `mcc` still runs in the machine and writes the assembly; the host assembler makes the bytes, with a `main` that only calls `run`. The bytes of a program are the code that can be reached from `run`, helpers included, and the data that it reads in the image. So they differ from those in ADR 0203, and the report says so. The cycles should agree with that ADR, which is a check.

**5. The 65C02's compiled code is rewritten, not compiled.** `mcc` has no room for a second set of instructions. A pass in `compare` goes over the assembly of the program and of the library, and replaces what it can prove is safe within a straight line of code: `LDA #0`/`STA` by `STZ`, `LDY #0`/`LDA (zp),Y` by `LDA (zp)`, `JMP` by `BRA` in reach, `TXA`/`PHA` by `PHX`. A register or flag must be written again before any label, jump or call, or the code stays. The report calls the numbers a lower bound for what a compiler could gain. Rejected: an option of `mcc`, as the backlog had it; it can come later if the numbers make it worthwhile.

**6. The 68000's compiled code.** `m68k-elf-gcc -m68000 -mshort -funsigned-char -ffreestanding`, once with `-Os` and once with `-O2`; `-m68030` for the 68030. `-mshort` gives an `int` of 16 bits, so the work is the same. One row without `-mshort` shows what 32 bits cost. `-fno-tree-loop-distribute-patterns` keeps loops from becoming calls of `memset`. `run` is compiled apart from its caller, so its work cannot be left out.

**7. Four programs by hand.** `sieve` (loops and an array), `crc` (shifts of 16 bits), `strings` (pointers) and `matrix` (multiplication, which the 6502 has no instruction for). They keep the algorithm of the C source, and the sources go into `crates/compare/asm/`. The 68030 runs the code of the 68000, and gets a version of its own only for `matrix`, where scaled indexes matter.

**8. Clock rates.** The report takes one rate for each processor and names the range: 6502 1 MHz (to 2), 65C02 2 MHz (to 4, later 14), 68000 8 MHz (to 16), 68030 25 MHz (16 to 50). The sources are named when the report is written, and a rate that they do not bear out is changed. Cycles are the main number, so a reader can take another rate.

**9. What the 68030 numbers assume.** A 32-bit memory; bus cycles of 2 clocks ("fast", as in the manual's tables) and of 5 ("slow", as with DRAM at 25 MHz); no bursts; the memory manager off; caches warm. The 68000 has 16-bit memory without wait states, 4 clocks for each access.

**10. Recorded numbers.** `crates/compare/numbers.tsv` has them, so that a run can write them. `make test` measures the 6502 and 65C02 against it, `make compare` all four. `make compare WRITE=1` records them and writes the tables of the report between two markers of `docs/processors.md`, and a test checks that the report has the recorded numbers.

## Risks / Trade-offs

- [`yac68k` is new, and nobody here has built it yet] → The first task of step two builds it and runs a program with cycles known from the manual. If it fails, Moira does the 68000, and the 68030 is planned again with the user.
- [The 68030's clocks are a model] → The report gives them rounded, with the known differences from a real computer. `MULU` always takes its longest time there, which weighs on `matrix`.
- [The rewriting breaks code that depends on a flag] → Only straight lines, a test for each pattern and each reason to refuse, and every result is compared.
- [The host assembler may not give the image of the machine's assembler] → The first task of the measurement compares them byte by byte.
- [`gcc` is much better than `mcc`, so compiled code compares compilers too] → The rows by hand show the processors; the report says this first.
- [Another version of `gcc` gives other numbers] → The version is recorded, and `make compare` names it when it differs.
