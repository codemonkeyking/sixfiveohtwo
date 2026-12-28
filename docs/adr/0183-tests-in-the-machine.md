# 183. Tests in C and assembly run in the machine

Date: 2026-12-27

## Status

Accepted

## Context

The programs of `examples/` were tested from Rust only: a test wrote a C program as a string, ran it and compared what it printed. That suits pictures, timing and random programs. For a rule of a game or a routine it is far from the code, and nobody can run it in the machine. So these were seldom written first.

## Decision

- **Two small frameworks**, `examples/lib/test/test.h` and `test.asm`. A test file is a program. The C one is a header with static functions, so the library of mini-C and its packing are not concerned. The assembly one has macros over routines that take what is wanted from behind the `JSR`, because macros of `asm` have no labels of their own. Its checks keep all registers.
- **They print TAP**, so the runner needs no knowledge of either language.
- **`/bin/tdd` runs the files and sums up.** A program cannot start another and wait, so `tdd` writes a script for the shell. Rejected: a chain through the queue. When a queued line needs a build, the rest of that line runs before the build.
- **The suites are a gate.** `make test` runs each file of `examples/test/` in a machine of its own, all at once. `make tdd` is the quick way for one or all.
- **The rule of test first covers C and assembly.** Rules and routines get a test in their own language. Pictures, sound, timing and whole sessions stay with Rust and the features.

## Consequences

- The first suites found two errors of `mcc`: a header with a type could not be included twice, and a NUL inside a string moved all later strings by one. Both are fixed.
- Programs that fill the memory, such as `rails`, leave little room for a suite. `TEST_BRIEF` leaves out the texts of the checks.
