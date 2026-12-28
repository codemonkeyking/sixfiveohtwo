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
| `make test` | Everything, and also these suites, one machine each |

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

## What they print

[TAP](https://testanything.org): `ok 1 - adds`, `not ok 2 - breaks`, and `1..2` at the end. Lines with `#` are what was wrong. Any program that prints this can be run by `tdd`.
