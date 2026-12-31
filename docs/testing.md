# Tests in C and assembly

Programs of `examples/` have tests in their own language, which run in the machine ([ADR 0183](adr/0183-tests-in-the-machine.md)). A file of tests is a program whose name ends in `_test.c` or `_test.asm`. Those of this repository are in `examples/test/`.

## Test first

1. Write a test of what the code shall do next, and run it: `make tdd T=test/rails_test.c`. It has to fail, and for the reason you expect.
2. Write the least that makes it pass.
3. Make the code better while the tests stay green. `make tdd` runs all of them, in a few seconds.

A bug starts with a test that shows it. To make code easy to test, keep rules apart from the screen, the keyboard and the timer: `rails.c` has `settle()` for the money and `deliver()` for what is seen.

## Running

| Command | What it runs |
| --- | --- |
| `make tdd` | All of `examples/test/`, on the host's command line |
| `make tdd T=test/num8_test.asm` | One file |
| `/$ tdd` | In the machine: `*_test.c` and `*_test.asm` of this directory and of `test/` |
| `/$ tdd a_test.c b_test.asm` | These files |
| `make coverage` | The same as `make tdd`, and which lines they ran; `T=` works too |
| `make test` | Everything, and also these suites, one machine each |
| `make check` | All four gates: `make test`, `make lint`, `make bdd` and `make specs`, the strict check of `openspec/` ([ADR 0199](adr/0199-a-strict-check-of-the-specs.md)) |

`tdd` shows a line for each file, and of one that fails what was wrong. It goes on after a file that fails, does not build or ends early. Its exit status is 1 if anything failed.

```
/$ tdd
test/rails_test.c: 6 tests
test/string_test.c: 6 tests, 1 failed
  # string_test.c:35: memcmp("ab", "ab", 2): -1, not 0
  not ok 3 - compares
2 files, 12 tests, 1 failed
```

A crash (`BRK`) or Ctrl+C ends the script that `tdd` runs, so there is no last line then.

## In C

```c
#include "../lib/test/test.h"

static void adds(void)
{
    EQ(2 + 2, 4);
}

int main(void)
{
    RUN(adds);
    return test_end();
}
```

| Check | What must hold |
| --- | --- |
| `EQ(got, want)` | Two numbers of 16 bits are the same |
| `STREQ(got, want)` | Two strings are |
| `OK(true)` | It is not 0 |

A check that fails is told, and the test goes on. To test functions of a program, include its source with another name for its `main`, as `rails_test.c` does. For a program that fills the memory, define `TEST_BRIEF` before the include: a wrong check then has its line but not its text. In a program with `#pragma paged`, put the tests in a segment too.

## In assembly

```asm
.include "../lib/test/test.asm"
.include "../lib/bin/num8.asm"

tests:
  test "adds two and two"
  LDA #2
  CLC
  ADC #2
  want_a 4
  want_c 0
  RTS
```

| Check | What must hold |
| --- | --- |
| `want_a n`, `want_x n`, `want_y n` | A register has this value |
| `want_c n`, `want_z n`, `want_n n` | A flag is 0 or 1 |
| `want_m address, n` | A byte in memory |
| `want_w address, n` | A word, low byte first |
| `want_s address, "text"` | A string that ends with a NUL |

The checks keep the registers and the flags, so several can follow one call. `test` begins a test and ends the one before. A failed check is told by its number in the test. Texts have at most 39 characters with the quotes and no comma. The framework uses `$FC`–`$FF`, and `$0E`–`$0F` when it prints.

Code that calls a routine by a name can get another one in a test: `num8_test.asm` has a `TCOUT` of its own that keeps what is printed.

## What they reach

`make coverage` prints which lines the tests ran, all together or one with `T=` ([ADR 0190](adr/0190-coverage-of-c-and-assembly.md)):

```
       %      lines  file
 65.5%  97 of 148      bin/sort.c
        never: 30-33, 53-89, 108, 160, 229-262
        one way only: 107, 159
```

- Only lines with instructions count, so a range goes over comments and declarations between them. The code of a statement belongs to its first line.
- `one way only` has the lines with a branch that always or never went: an `if` whose other case no test has, or a loop that always runs once.
- Test files and the frameworks are left out. The files of `lib/mcc` are the packed library, and only what a test uses of it is there.
- There is no minimum. What Rust and `features/` test, such as most of `rails`, does not count here.

It is `six -coverage`, which also works for any other program: `six -headless -root examples -coverage examples/bin/wc.asm`. Several files have commas between them, and no two may have the same name.

## What they print

[TAP](https://testanything.org): `ok 1 - adds`, `not ok 2 - breaks`, and `1..2` at the end. Lines with `#` are what was wrong. Any program that prints this can be run by `tdd`.

## The debugger

For a program with a source there is `dbx` ([c.md](c.md#the-debugger)), and [an editor](../editors/vscode/README.md) with `six -debug :4711`. The monitor runs any program step by step ([ADR 0187](adr/0187-debugger-in-the-monitor.md)). `mon` with a source, in assembly or C, loads the program and its names:

```
/$ mon hello.c
$0A00
* BP @puts
$0BEA puts
* G A00
A=$02 N=0 Z=0 PC=$0BEA CYC=585
break
X=$F7 Y=$01 S=$F9 V=0 D=0 I=0 C=1
puts:
$0BEA: A0 00     LDY #$00
* S
```

| Command | What it does |
| --- | --- |
| `BP addr` | Sets a breakpoint, or takes it away. `BP` lists them; there can be 8 |
| `G addr`, `G` | Runs from an address; goes on after a stop |
| `S`, `S addr` | Runs one instruction, the next or the one at an address |
| `N`, `N addr` | The same, but a `JSR` runs to its return |
| `D @main.@done` | Lists instructions with their labels |

- `@name` is a label of the program, a function of a C program, or a constant of an assembly program from `$0100` up. Capitals count.
- A stop shows the instruction that comes next. `main+5` is 5 bytes behind `main`.
- Memory can be read and changed while the program waits. The monitor itself uses `$1F`–`$23`, `$27`–`$59`, `$90`–`$9F`, the stack and `$0200`–`$02FF`: there it shows its own bytes, and the program gets its own back when it goes on.
- The timer stops with the program, and the sound ends. The program and the monitor share the screen.
- A program that waits for a key gets the next one that is typed. It has no arguments, and `BRK`, the end of a frame, is a stop.
- `X`, a new `G addr`, and another `mon file` end a program that waits. Breakpoints and names stay until the next `mon file`.

## Other processors

`make compare` measures the programs of `examples/mcc/bench` on the 6502, 65C02, 68000 and 68030, and fails when a number differs from the recorded one. [processors.md](processors.md) has the numbers and what they assume ([ADR 0205](adr/0205-a-comparison-of-processors.md)).

| Command | What it does |
|---|---|
| `make compare` | Measures all programs; needs `m68k-elf-gcc`, `m68k-elf-binutils` and a C++ compiler, and says how to get what is missing |
| `make compare WRITE=1` | Records the numbers and writes the tables of the report |
| `make cmos-cases` | Fetches 1 GB of cases for the opcodes of the 65C02, and runs them |

`make test` checks the numbers of the 6502 and the 65C02 without those tools. So a change of `mcc` or its library that changes the speed or size of a program fails it until the numbers are recorded again.
