# 203. Faster code from mini-C, with register variables in zero page

Date: 2026-12-29

## Status

Accepted. Superseded in part by [ADR 0206](0206-a-compiler-in-two-halves.md): the compiler is two programs now, and `&` is refused on every variable declared `register`.

## Context

What `mcc` wrote was far from assembly by hand: nearly each step went through a helper and `MCAC`. A sieve of 1,024 flags took 1,798,577 cycles, against 138,812 by hand. The compiler has one pass and must fit in its own limits, so a syntax tree or a pass over the assembly was no choice. `rails` had 0.5 KB of main memory left, so the code could not grow either.

## Decision

- **`register` keeps a variable in zero page**, at `$60`–`$6F`: eight at once of `char`, `int`, `unsigned` or pointers, locals or parameters. One more, or a `long`, is a plain variable. `&` of one is an error. `mcc` does not choose by itself, because it does not know the uses of a variable when it writes the first.
- **The function that is called saves.** Its `EN_name` keeps what it will use in its own frame (`MCSV1`–`MCSV8`), and `E_name` gets it back (`MCRS1`–`MCRS8`). So recursion, calls through pointers and between segments, and interrupt handlers need nothing more.
- **A value may wait in more places** before it goes to `MCAC`: a byte in A with its high byte 0, the carry or the borrow; a word in A and X; a comparison in the flags; or an element that an indexed instruction reaches. What does not know these writes them out first with `g_flush`.
- **In place, without a helper:** `+ - & | ^` and comparisons of unsigned bytes, `INC` and `DEC` of globals and registers, elements of global arrays with a byte index, everything that has a `register` pointer or word at both ends. `&&` and `||` branch without making 0 or 1.
- **An address given as a number keeps its load and store.** `INC` stores twice, which a device could see.
- **Words in the frame keep the helpers.** Code in place would be longer.
- **`mcc -g` writes `;@r` and `;@q`** for a register variable and such a parameter, and `RS_name` with how many a function saves. The debugger looks for a caller's variable in the first inner frame that saved it.
- **Benchmarks of our own** in `examples/mcc/bench`, in the manner of the Stanford set and the BYTE sieve. A test has the cycles and bytes of each, with and without `register`, and fails when one gets worse by more than 2%. Dhrystone is one number for a mix that does not say what to improve, and Whetstone needs `float`.

Rejected: `$D8`–`$FF` for the variables, which the docs give to assembly of the program; and an option for the old code, which would double what is tested.

## Consequences

Cycles of one run and bytes of the image, before and now:

| Benchmark | Before | Now | With `register` | Bytes before | Now | With `register` |
| --- | --- | --- | --- | --- | --- | --- |
| `calls` | 146,327 | 146,327 | 144,327 | 2,498 | 2,498 | 2,744 |
| `crc` | 416,985 | 317,119 | 199,580 | 2,718 | 2,638 | 2,768 |
| `matrix` | 1,151,297 | 1,057,324 | 1,017,637 | 2,831 | 2,759 | 2,852 |
| `queens` | 626,944 | 251,835 | 229,286 | 2,716 | 2,641 | 2,773 |
| `records` | 70,706 | 64,420 | 34,221 | 2,646 | 2,623 | 2,745 |
| `sieve` | 1,798,846 | 1,798,846 | 279,799 | 2,548 | 2,548 | 2,594 |
| `sort` | 867,980 | 867,705 | 459,111 | 3,181 | 3,169 | 3,422 |
| `strings` | 128,055 | 122,407 | 15,515 | 2,850 | 2,843 | 2,927 |

| Program, source unchanged | Bytes before | Now |
| --- | --- | --- |
| `chess` | 28,578 | 27,082 |
| `lunar` | 27,524 | 26,434 |
| `rails` | 40,422 | 38,173 |
| `sudoku` | 28,815 | 26,302 |
| `xmas` | 19,268 | 17,904 |

| Tool, on `xmas.c` | Cycles before | Now, with `register` in its busiest functions |
| --- | --- | --- |
| `cpp` | 370,846,127 | 297,176,455 |
| `mcc` | 413,928,298 | 297,326,179 |
| `asm` | 697,905,231 | 532,110,585 |

- Words that are not `register` and stay in the frame gain nothing: the plain sieve is as slow as before.
- `register` is not free. A function pays about 50 cycles a call for each, so it pays off in loops and not in a function that does one thing: it made `outc` of `cpp` and `put` of `asm` slower. The first one also brings some 100 bytes of helpers.
- `mcc` is now 10 KB larger, and its limit of 254 functions was reached. Some small functions became macros, and strings that are used often became arrays, as 8 KiB of literals was full too.
- Assembly of a program that uses `$60`–`$6F` must keep what is there. None in `examples/` did.
