# 194. Tests that show how far they are

Date: 2026-12-28

## Status

Accepted

## Context

The job `test` of a pull request ran for ten minutes without a line of output, until somebody canceled it. A gate wrote to a file and showed it only after a failure, and `each-test.sh` named a test only when it failed. What was left at the end could be read only from the processes that GitHub had to stop: one test of `dbx`.

Each of the 15 tests of `dbx` built the debugger itself, one of them six times, and under coverage a build takes seconds. Two runs before had stopped at the first file with a failure, so they showed one error at a time and never got as far as `dbx`.

## Decision

- **Each test under coverage says when it begins and when it ends**, with its file and how long it took. One that began and did not end is the one that is stuck.
- **CI shows the output as it comes** (`LIVE`, which is `CI` if it is not set). On one's own computer a gate stays quiet, and says which files to follow.
- **All files run although one has failed** (`--no-fail-fast`), so one run shows all failures.
- **The job `test` ends after 20 minutes.** It takes 5 to 8.
- **What many tests need is built once.** The first test of `dbx` that needs it builds it into `target/tmp`, and the others wait for a lock on a file, also in other processes. The key is the sum of all that the build reads, as in the cache of `six` ([0159](0159-no-more-cc65.md)).

Rejected: a limit for each test, as nobody knows how slow a computer may be, and an image of `dbx` in the repository only for its tests.

## Consequences

- The log of `test` is longer, by two lines for each test.
- The parts of a gate run at once, so in CI their lines are mixed. Each names its file.
