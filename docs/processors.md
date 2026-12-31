# The same work on other processors

How much faster would the same work be on the processors that came after the 6502, and how much smaller its code? The machine stays an NMOS 6502 ([ADR 0048](adr/0048-masswerk-nmos-cycles.md)); this is a measurement ([ADR 0205](adr/0205-a-comparison-of-processors.md)).

## What the numbers say

- **At the same clock, the 6502 beats the 68000 on bytes.** By hand, it needs 0.45 to 0.75 of the cycles for `sieve`, `crc` and `strings`. A 68000 takes at least 4 clocks for each access to memory, and a 6502 one.
- **Where 16 bits or a multiplication matter, the 68000 wins.** It has `MULS`, so `matrix` takes less than half of the cycles.
- **At their usual clocks, each step is large.** By hand, a 68000 at 8 MHz is 4 to 18 times as fast as a 6502 at 1 MHz, and a 68030 at 25 MHz is 5 to 6 times as fast as that 68000: 22 to 92 times the 6502.
- **The 65C02 is hardly faster at the same clock.** With its new instructions, the code of `mcc` takes up to 10% fewer cycles (`strings` with `register`; most programs 1% to 5%) and 2% to 6% fewer bytes. By hand, the sieve gains 13% from `STZ`, and `crc` nothing.
- **A 68000 is far kinder to a compiler.** `gcc -O2` comes within 8% to 59% of the cycles of code by hand there, and `mcc` takes 3 to 15 times those of code by hand on the 6502, even with `register`. Much of this is the compiler: `gcc` is a large one of today, and `mcc` runs inside the 6502. So compare processors by hand, and see in the compiled code what a user of C would get.
- **Compiled code is 3 to 6 times smaller** on the 68000 with `-Os`. By hand the sizes are close, but for `matrix`, where the 6502 has to multiply in a loop.
- **The caches of the 68030 matter as much as its memory is slow.** With fast memory, turning them off costs 5% to 19%, and with slow memory 33% to 95%. With them on, slow memory costs little, but up to 43% in `calls`, which writes to the stack all the time: a write goes to memory.
- **Scaled indexes do not pay here.** `matrix` with them takes 5% more clocks than with pointers.

## What the numbers assume

- **The programs** are those of `examples/mcc/bench`. Each version has the same algorithm and must give the same result. By hand there are four, in `crates/compare/asm/`. They are plain code, not the fastest possible.
- **Cycles** are those of one run after the first, called directly in memory without devices, so without the shell, printing, interrupts or video.
- **Bytes** are the code that a program can reach from its first instruction, helpers of the library included, and the data that it reads. Its startup and its variables are not in them. [ADR 0203](adr/0203-faster-code-from-mini-c.md) counts whole images, so its numbers are larger.
- **Milliseconds** are cycles at a clock rate that was usual:

  | Processor | Clock | Why |
  |---|---:|---|
  | 6502 | 1 MHz | Near the [1.023 MHz](https://en.wikipedia.org/wiki/Apple_IIe) of an Apple II. It was sold for 2 MHz too |
  | 65C02 | 2 MHz | The middle of the [1, 2 and 4 MHz](https://en.wikipedia.org/wiki/WDC_65C02) that it was first sold for. An [Apple IIc](https://en.wikipedia.org/wiki/Apple_IIc) ran at 1.023 MHz and an [Apple IIc Plus](https://en.wikipedia.org/wiki/Apple_IIc_Plus) at 4 |
  | 68000 | 8 MHz | The fastest of the [first grades](https://en.wikipedia.org/wiki/Motorola_68000), 4, 6 and 8 MHz; later ones reached 16.67 |
  | 68030 | 25 MHz | That of a [Macintosh IIci](https://en.wikipedia.org/wiki/Macintosh_IIci). [Others](https://en.wikipedia.org/wiki/Motorola_68030) had 16 to 50 |

### The 65C02

- It is WDC's. Its cycles agree with published test data for each opcode (`make cmos-cases`), but for `$5C`, which no program here uses.
- **Compiled code** is that of `mcc -65c02` ([ADR 0206](adr/0206-a-compiler-in-two-halves.md)). It uses `STZ`, pointers without Y, and `BRA` within a page. The library is 6502 code, in which `crates/compare/src/rewrite.rs` puts the new instructions where it can prove that this is safe. Until 2026-12-30 it did so in all of the code. The compiler gains more, because it knows what is needed later: 4% of the cycles of `sieve` with `register`, and 9% of those of `strings`.

### The 68000 and the 68030

- **The emulator** is [yac68k](https://github.com/j3tm0t0/yac68k) at commit `7bf618e`. For the 68000, all 20 versions of the programs here take the same clocks, one for one, in [Moira](https://github.com/dirkwhoffmann/Moira) 3.0 with its precise timing, which was tried by hand on 2026-12-30.
- **The compiler** is `m68k-elf-gcc` 16.2.0 with binutils 2.47, and `-m68000` or `-m68030`. Its options are `-std=c99 -ffreestanding -funsigned-char -fno-tree-loop-distribute-patterns -fno-optimize-crc -ffunction-sections`, `-Os` or `-O2`, and `-mshort`, which gives an `int` the 16 bits that `mcc` has. Without `-fno-optimize-crc`, `-O2` puts a table of 512 bytes in the place of the loop of `crc`. The last table shows `sort` with an `int` of 32 bits.
- **The 68000** has 16 bits of memory without wait states, so 4 clocks for each access.
- **The 68030** has 32 bits of memory. "Fast" is a bus cycle of 2 clocks, as in the tables of the manual. "Slow" is one of 5: the 3 of an asynchronous cycle and 2 wait states. That is our assumption for DRAM: at 25 MHz it is 200 ns, for chips of [80 ns](https://en.wikipedia.org/wiki/Macintosh_IIci) and what is between them and the processor. The tables with one column for the 68030 have the caches on and slow memory. There are no bursts, writes do not fill the data cache, and the memory manager is off. By hand it runs the code of the 68000.
- **The clocks of the 68030 are a model**, made from the tables in section 11 of its [manual](https://www.nxp.com/docs/en/reference-manual/MC68030UM.pdf), so read them as good to some percent. With the caches on, the loops that our tests time agree with the manual. With them off, they agree or are one clock less for each turn, by where the code is in memory. `yac68k` compares nine sequences with a real 68030, and six agree. Multiplications take the most clocks that the manual gives: 28 for `MULU.W`, which took 26 there, so `matrix` may be some 4% too slow. A call with its return takes about a clock more than it did.

## Measure it again

`make compare` measures everything and fails when a number differs from `crates/compare/numbers.tsv`. `make compare WRITE=1` records new numbers and writes the tables below. It needs `m68k-elf-gcc` and `m68k-elf-binutils` (`brew install` has both) and a C++ compiler, and fetches the emulator into `target/compare/`. `make test` checks the numbers of the 6502 and the 65C02, and needs none of them.

## The numbers

<!-- numbers: written by make compare WRITE=1 -->

### Code by hand

Cycles:

| Program | 6502 | 65C02 | 68000 | 68030 |
|---|---:|---:|---:|---:|
| `sieve` | 69,691 | 60,825 | 102,474 | 55,375 |
| `crc` | 13,455 | 13,455 | 17,886 | 9,397 |
| `strings` | 4,583 | 4,581 | 10,134 | 5,316 |
| `matrix` | 100,390 | 100,100 | 45,374 | 27,158 |

Milliseconds:

| Program | 6502 | 65C02 | 68000 | 68030 |
|---|---:|---:|---:|---:|
| `sieve` | 69.7 | 30.4 | 12.8 | 2.21 |
| `crc` | 13.5 | 6.73 | 2.24 | 0.376 |
| `strings` | 4.58 | 2.29 | 1.27 | 0.213 |
| `matrix` | 100 | 50.0 | 5.67 | 1.09 |

Bytes:

| Program | 6502 | 65C02 | 68000 | 68030 |
|---|---:|---:|---:|---:|
| `sieve` | 117 | 123 | 72 | 72 |
| `crc` | 50 | 50 | 52 | 52 |
| `strings` | 162 | 160 | 164 | 164 |
| `matrix` | 194 | 183 | 116 | 116 |

### Code of a compiler

Cycles:

| Program | 6502 `mcc` | 65C02 `mcc` | 68000 `-Os` | 68000 `-O2` | 68030 `-Os` | 68030 `-O2` |
|---|---:|---:|---:|---:|---:|---:|
| `calls` | 144,055 | 140,550 | 30,102 | 19,594 | 16,264 | 12,729 |
| `crc` | 199,309 | 194,534 | 28,850 | 25,778 | 15,660 | 14,206 |
| `matrix` | 1,024,342 | 1,002,293 | 51,412 | 48,812 | 30,092 | 29,148 |
| `queens` | 229,014 | 227,485 | 123,496 | 127,762 | 59,408 | 55,510 |
| `records` | 33,937 | 33,473 | 10,160 | 8,206 | 4,626 | 3,771 |
| `sieve` | 279,528 | 268,376 | 218,664 | 162,694 | 137,976 | 88,433 |
| `sort` | 458,854 | 448,756 | 104,294 | 89,906 | 40,324 | 42,353 |
| `strings` | 15,253 | 13,701 | 16,764 | 11,400 | 8,011 | 5,528 |

Milliseconds:

| Program | 6502 `mcc` | 65C02 `mcc` | 68000 `-Os` | 68000 `-O2` | 68030 `-Os` | 68030 `-O2` |
|---|---:|---:|---:|---:|---:|---:|
| `calls` | 144 | 70.3 | 3.76 | 2.45 | 0.651 | 0.509 |
| `crc` | 199 | 97.3 | 3.61 | 3.22 | 0.626 | 0.568 |
| `matrix` | 1024 | 501 | 6.43 | 6.10 | 1.20 | 1.17 |
| `queens` | 229 | 114 | 15.4 | 16.0 | 2.38 | 2.22 |
| `records` | 33.9 | 16.7 | 1.27 | 1.03 | 0.185 | 0.151 |
| `sieve` | 280 | 134 | 27.3 | 20.3 | 5.52 | 3.54 |
| `sort` | 459 | 224 | 13.0 | 11.2 | 1.61 | 1.69 |
| `strings` | 15.3 | 6.85 | 2.10 | 1.43 | 0.320 | 0.221 |

Bytes:

| Program | 6502 `mcc` | 65C02 `mcc` | 68000 `-Os` | 68000 `-O2` | 68030 `-Os` | 68030 `-O2` |
|---|---:|---:|---:|---:|---:|---:|
| `calls` | 523 | 511 | 132 | 1,076 | 132 | 1,076 |
| `crc` | 610 | 586 | 108 | 176 | 108 | 176 |
| `matrix` | 762 | 727 | 152 | 156 | 148 | 156 |
| `queens` | 563 | 550 | 168 | 240 | 160 | 224 |
| `records` | 670 | 642 | 124 | 164 | 124 | 156 |
| `sieve` | 374 | 350 | 68 | 92 | 76 | 100 |
| `sort` | 1,382 | 1,338 | 256 | 360 | 220 | 340 |
| `strings` | 931 | 883 | 308 | 388 | 304 | 384 |

### Code of `mcc` without `register`

Cycles:

| Program | 6502 `mcc` | 65C02 `mcc` |
|---|---:|---:|
| `calls` | 145,911 | 142,118 |
| `crc` | 316,848 | 308,035 |
| `matrix` | 1,057,045 | 1,041,886 |
| `queens` | 251,564 | 239,614 |
| `records` | 64,149 | 64,029 |
| `sieve` | 1,798,574 | 1,760,859 |
| `sort` | 867,421 | 853,496 |
| `strings` | 121,773 | 120,617 |

Milliseconds:

| Program | 6502 `mcc` | 65C02 `mcc` |
|---|---:|---:|
| `calls` | 146 | 71.1 |
| `crc` | 317 | 154 |
| `matrix` | 1057 | 521 |
| `queens` | 252 | 120 |
| `records` | 64.1 | 32.0 |
| `sieve` | 1799 | 880 |
| `sort` | 867 | 427 |
| `strings` | 122 | 60.3 |

Bytes:

| Program | 6502 `mcc` | 65C02 `mcc` |
|---|---:|---:|
| `calls` | 561 | 544 |
| `crc` | 602 | 570 |
| `matrix` | 769 | 727 |
| `queens` | 551 | 519 |
| `records` | 681 | 663 |
| `sieve` | 563 | 536 |
| `sort` | 1,296 | 1,268 |
| `strings` | 1,005 | 981 |

### The 68030: code by hand

Cycles:

| Program | Caches on, fast | Caches on, slow | Caches off, fast | Caches off, slow |
|---|---:|---:|---:|---:|
| `sieve` | 52,579 | 55,375 | 62,559 | 103,053 |
| `crc` | 9,381 | 9,397 | 10,756 | 17,835 |
| `strings` | 5,298 | 5,316 | 6,003 | 9,740 |
| `matrix` | 26,693 | 27,158 | 28,104 | 39,711 |

### The 68030: by hand, scaled indexes

Cycles:

| Program | Caches on, fast | Caches on, slow | Caches off, fast | Caches off, slow |
|---|---:|---:|---:|---:|
| `matrix` | 28,101 | 28,571 | 30,472 | 43,935 |

Bytes:

| Program | Caches on, fast | Caches on, slow | Caches off, fast | Caches off, slow |
|---|---:|---:|---:|---:|
| `matrix` | 116 | 116 | 116 | 116 |

### The 68030: `gcc -Os`

Cycles:

| Program | Caches on, fast | Caches on, slow | Caches off, fast | Caches off, slow |
|---|---:|---:|---:|---:|
| `calls` | 13,806 | 16,264 | 15,746 | 28,980 |
| `crc` | 15,552 | 15,660 | 17,321 | 27,471 |
| `matrix` | 29,672 | 30,092 | 32,003 | 46,300 |
| `queens` | 53,798 | 59,408 | 59,144 | 99,339 |
| `records` | 4,225 | 4,626 | 4,729 | 8,122 |
| `sieve` | 132,147 | 137,976 | 142,974 | 231,222 |
| `sort` | 39,231 | 40,324 | 43,412 | 71,294 |
| `strings` | 7,858 | 8,011 | 9,095 | 15,623 |

### The 68030: `gcc -O2`

Cycles:

| Program | Caches on, fast | Caches on, slow | Caches off, fast | Caches off, slow |
|---|---:|---:|---:|---:|
| `calls` | 8,916 | 12,729 | 9,578 | 16,968 |
| `crc` | 14,154 | 14,206 | 15,893 | 25,254 |
| `matrix` | 28,652 | 29,148 | 30,868 | 44,125 |
| `queens` | 51,516 | 55,510 | 56,852 | 99,595 |
| `records` | 3,346 | 3,771 | 3,768 | 6,699 |
| `sieve` | 83,624 | 88,433 | 89,328 | 143,926 |
| `sort` | 40,299 | 42,353 | 43,435 | 71,126 |
| `strings` | 5,506 | 5,528 | 6,025 | 10,171 |

### The 68000: the size of an `int`

Cycles:

| Program | `-Os`, 16 bits | `-Os`, 32 bits | `-O2`, 16 bits | `-O2`, 32 bits |
|---|---:|---:|---:|---:|
| `sort` | 104,294 | 110,432 | 89,906 | 104,426 |

Bytes:

| Program | `-Os`, 16 bits | `-Os`, 32 bits | `-O2`, 16 bits | `-O2`, 32 bits |
|---|---:|---:|---:|---:|
| `sort` | 256 | 232 | 360 | 336 |

<!-- end of the numbers -->
