# Design

## Context

`make functional` already fetches a GPL test into `internal/cpu/testdata`, a Go test skips when the file is missing, and CI runs the target so it fails instead. This change copies that shape. The godog `world` in `features/` already mounts a root, copies the compiler in (`miniC`) and drives the shell, so the suite reuses it.

c-testsuite layout: `tests/single-exec/NNNNN.c`, `NNNNN.c.expected`, `NNNNN.c.tags`, and `NNNNN.c.otags` (origin and license). Tags seen: `c89` (174), `c99` (43), `c11` (2), `needs-cpp` (96), `needs-libc` (63), `portable` (218). Tests use `main()` and `return` for the exit code, and compare stdout.

## Decisions

- **c-testsuite, not another suite.** It has expected outputs, tags that select C89, tests small enough for a 47 KB program space, and per-test licenses. Considered and not chosen: gcc.c-torture (GPL, about 1,500 files, mostly beyond C89 and written against 32-bit int), Plum Hall and Perennial (commercial), and the mcpp validation suite (BSD; preprocessor only, a good second suite once function-like macros and `#if` land).
- **Pinned commit `5c7275656d751de0e68b2d340a95b5681858ed07`.** Fetched as a tarball with `curl`, unpacked into `features/testdata/c-testsuite/` (gitignored). A new pin is a deliberate edit.
- **Only `c89`-tagged tests.** Tests that also carry `needs-cpp` stay in: they fail now on `unsupported: function-like macro` or `#if`, and the skip list says so. That is the point, since they tell us what to build next.
- **One shell session per batch.** A session of about 30 tests keeps the run to a few minutes, and a test that hangs is cut off by a cycle limit rather than failing the whole run.
- **Output only.** A test passes when `mcc` succeeds and the program's output matches. The shell does not report the exit status, so a test that returns nonzero with the expected output would pass; accepted, because the suite's tests print on failure.
- **Skip list.** `features/c-testsuite.skip`, one `NNNNN reason` per line, sorted. Reasons are our own words, grouped by cause (function-like macro, `#if`, `float`, `long long`, 32-bit int, library function). A passing test on the list fails the run.
- **Not part of `make test` or `make bdd`.** It needs a download. CI runs `make c-testsuite` as a separate step after `make functional`; the path-aware gate table treats `features/` and `examples/` as bdd inputs already.

## Risks / Trade-offs

- A suite that has been idle since 2020 gives a fixed target; that is a feature for a regression gate, and a new pin is a deliberate edit.
- Tests that assume a 32-bit `int` (for example the factorial of 10) can never pass on this 16-bit target. They go on the skip list with the reason `32-bit int`; making `int` 32 bits is not planned.
- Downloading in CI adds a network dependency; the existing `make functional` already has it.
