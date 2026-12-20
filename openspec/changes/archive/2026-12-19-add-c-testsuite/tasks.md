# Tasks

## 1. Fetch and run

- [x] 1.1 `make c-testsuite-fetch` (pinned commit, tarball, ignored directory), `.gitignore`, and a `NOTICE` entry naming c-testsuite, scc (ISC) and tinycc (LGPL).
- [x] 1.2 A Go test in `features/` that selects the `c89` tests, mounts a root with the compiler, compiles and runs them in batches of about 30 with a cycle limit, and compares output with `.expected`; skipped when unfetched unless `C_TESTSUITE_REQUIRED` is set.
- [x] 1.3 `make c-testsuite` (fetch, then run with the suite required) and a `make help` line.

## 2. Skip list

- [x] 2.1 Run once, triage the two tests that stop on an unknown opcode (`00033`, `00127`): fix `mcc` if it is wrong, otherwise skip with a reason.
- [x] 2.2 Write `features/c-testsuite.skip` with a reason for every other failure; fail the run on a new failure and on a skipped test that passes; print the pass, skip and fail counts.
- [x] 2.3 Go tests for the list parser and the comparison, so `features/` keeps its coverage.

## 3. Finish

- [x] 3.1 CI step after `make functional`, ADR 0092 and its index entries, and a short section in `docs/mini-c.md` with the current counts.
- [x] 3.2 Update the deck sources `glance` (92 ADRs) and `next`.
- [x] 3.3 Run `make test`, `make lint`, `make bdd` and `make c-testsuite`.
