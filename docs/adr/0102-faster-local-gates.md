# 102. Faster test and Godog gates

Date: 2026-12-21

## Status

Superseded by ADR 0142

## Context

`make test` took 157 s and `make bdd` 136 s on a 10-core Mac. Atomic coverage counters took `internal/computer` from 16 s to 143 s, because tests drive the memory manager's byte loops millions of times. Godog ran its scenarios one at a time, and most of its time is emulating the mini-C compiler and the assembler: 8 of 273 scenarios took 82 s.

## Decision

- `make test` tests its packages in parallel and counts coverage with `-covermode=set`. No test uses `t.Parallel`, and the floor only asks whether a statement ran.
- `make bdd` builds the features test binary once and runs `BDD_JOBS` copies (default: the CPU count). Each copy claims its next scenario by creating a file in a shared directory, so the load balances without naming slow scenarios. Processes, not goroutines, because scenarios change the working directory.
- `computer.New` assembles the ROM sources once per process and copies the memory image.
- `make lint` stays sequential. Running its three tools together was slower from a cold cache (28 s against 21 s).

Rejected: tagging slow scenarios to skip them in the local hook, which would leave only CI to catch a break in them.

## Consequences

- `make test` takes about 19 s and `make bdd` about 50 s, with every scenario still run. CI uses the same targets.
- `make bdd` no longer reuses Go's cached test result, so it always runs.
- A plain `go test ./features` still runs everything in one process.
- A scenario must not depend on another one or on a fixed path outside its workspace, because two can run at once.
