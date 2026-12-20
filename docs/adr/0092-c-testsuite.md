# 92. Test mini-C against c-testsuite

Date: 2026-12-19

## Status

Accepted

## Context

mini-C was tested with samples we wrote against what we had built. To reach ANSI C89 we need programs written by others, with known-good output. Candidates: gcc.c-torture (GPL, about 1,500 files, mostly beyond C89 and written for a 32-bit `int`), Plum Hall and Perennial (commercial), the mcpp validation suite (BSD; preprocessor only), and [c-testsuite](https://github.com/c-testsuite/c-testsuite): 220 single-file programs from the scc and tinycc projects, 174 tagged `c89`, each with an expected output file. The tests are ISC (scc) and LGPL (tinycc) licensed, so they are not committed, as with Klaus Dormann's 6502 test.

## Decision

- **Fetched, not committed.** `make c-testsuite-fetch` downloads the tarball of commit `5c72756` into `features/testdata/` (git-ignored). `NOTICE` names the suite and the two licenses.
- **The run.** `TestCTestSuite` in `features/` takes every test tagged `c89`. Each gets a fresh machine and root: `mcc t.c`, then `./t.asm`, and the output is compared with `.expected` after trimming trailing blanks. A run hook stops any program that passes 5 billion cycles (the slowest test, a prime sieve, needs about 2 billion). The test is skipped when the suite is not fetched; `make c-testsuite` fetches it and sets `C_TESTSUITE_REQUIRED`, so CI fails instead of skipping.
- **The skip list.** `features/c-testsuite.skip` has one `NNNNN reason` line per test that does not pass. The run fails when a test outside the list fails, and when a listed test passes, so the list always matches the compiler. It prints the counts: 101 passed, 73 skipped, 0 failed.
- **Output only.** The shell does not report the exit status, so a test that returns nonzero with the expected output passes. The suite's tests print on failure.
- **CI.** `make c-testsuite` runs in the Go test job after `make functional`; the gate table already runs that job for changes under `examples/` and `features/`.

## Consequences

- The suite found a real bug on its first run: in a program without `<stdio.h>`, `MCFCLOSEALL: RTS` followed `MCEND:`, so the first global overwrote the `RTS` and `main` returning crashed (test 00033). Fixed in this change, with a feature scenario.
- The 73 skipped tests are the map for what is missing from C89, by reason: conditional directives (15), function-like macros (14), function pointers (8 and one pointer to array), `float`/`double` (7), `typedef` of an anonymous struct (3), and a long tail of one or two each, among them repeated tentative definitions, adjacent string literals, names over 15 characters and `long long`. Each later change takes its tests off the list.
- Two skips are not goals: a test that assumes a 32-bit `int`, and two that need GNU or C99 features although tagged `c89`.
- The suite has been idle since 2020, so it is a fixed target; a new pin is a deliberate edit of the Makefile.
