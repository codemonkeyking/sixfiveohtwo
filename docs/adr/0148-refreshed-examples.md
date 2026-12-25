# 148. Examples use what the machine has, and some stay simple

Date: 2026-12-25

## Status

Accepted

## Context

The examples were written while the kernal grew. `life`, `orbits`, `ttt`, `snake`, `clock`, `vi` and `sleep` still did by hand what the memory manager, FOVAL, PRINT, the interval timer, the sound device and SYSERRT do now, so a reader learned the old way from them.

## Decision

- **These stay simple on purpose,** as first programs to read, with one feature each: `hello-world`, `hello.c`, `lorem`, `dots`, `scroll`, `rscroll`, `wheel`, `beep`, `ticks`, `echo` and `cecho`. They are not to be extended to show more.
- **The others use the current call for a job.** `life` moves its next page into place with one command. `orbits` draws with FOVAL. `ttt` and `snake` print with PRINT, and each mark, result, bite and crash has a sound that fades by itself. `clock` draws its rim as two discs. `vi` and `sleep` print with PRINT, and `vi` has its error texts from SYSERRT.
- **`orbits` takes its pace from the timer,** six ticks of 17,833 cycles a frame. Before, its slow disks happened to make a frame of about 107,000 cycles, for which the launch and the flybys are fitted.
- Rejected: `snake` in hires and new physics steps for `orbits`. Those would be other programs.

## Consequences

- A generation of `life` takes up to 305,667 cycles, from 344,593. A frame of `orbits` needs 54,334 of its 107,000.
- A mission year in `orbits` lasts 60.1 seconds, whatever a frame draws.
- SYSERRT has a caller outside the shell.
