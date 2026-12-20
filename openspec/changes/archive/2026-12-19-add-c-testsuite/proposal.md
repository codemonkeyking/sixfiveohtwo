# Proposal

## Why

mini-C is tested with 15 hand-written samples that we wrote against what we built, so they share our blind spots. To reach ANSI C89 (K&R second edition) we need programs written by other people, with known-good output. [c-testsuite](https://github.com/c-testsuite/c-testsuite) is the best fit found: 220 single-file programs, 174 tagged `c89`, each with an `.expected` output file, about 100 KB in all. The tests come from the scc and tinycc projects. A trial run of the 174 against the current `mcc` compiled 103 and ran 99 of them; 96 printed the expected output. Three differ, two of which look like real code-generation bugs, so the suite already finds defects.

## What Changes

- `make c-testsuite-fetch` downloads c-testsuite at a pinned commit into an untracked directory. The tests are LGPL (tinycc) and ISC (scc) licensed, so they are not committed; this follows Klaus Dormann's 6502 test.
- A Go test compiles each `c89` test with `mcc`, runs it, and compares its output with `.expected`. It is skipped when the suite is not fetched, and `make c-testsuite` fetches and requires it.
- A committed skip list records every test that does not pass yet, with the reason in a few words. The run fails on a new failure, and also when a skipped test starts to pass, so the list stays true.
- The two suspected code-generation bugs are triaged: fixed if `mcc` is wrong, skipped with a reason if the test needs something outside C89 on a 16-bit machine.
- CI runs `make c-testsuite` next to `make functional`; `NOTICE` and an ADR record where the tests come from.

## Capabilities

### New Capabilities
- `c-testsuite`: running an external C89 conformance suite against `mcc`, with a skip list that must match the results.

### Modified Capabilities
None.

## Impact

- New: Makefile targets, a test and a skip list in `features/`, a CI step, ADR 0092, a `NOTICE` entry.
- No change to `mcc` unless triage finds a bug, which is then fixed here.
- The remaining failures are unsupported features (function-like macros, `#if`, `float`, `long long`, a few library functions). Each becomes its own later change, and its tests leave the skip list when it lands.
