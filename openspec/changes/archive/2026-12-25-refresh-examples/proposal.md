# Proposal

## Why

Several examples were written before the kernal had shapes, block copies, `PRINT`, the timer and sound, and still do by hand what those do now. An example should show how the machine is meant to be used.

Every program in `examples/` was compared with `include/kernal.asm`, `include/os.asm` and `include/six.h`:

| Example | Still did by hand | |
| --- | --- | --- |
| `life.asm` | copied 1,150 cells and colors a byte at a time, repainted the banner each frame, multiplied by 80 with shifts | rewritten |
| `orbits.asm` | drew its disks pixel by pixel, and kept its pace by being slow | rewritten |
| `ttt.asm` | printed letter by letter, was silent, and showed a new score only in the next game | rewritten |
| `snake.c` | printed letter by letter, cleared its grid in a loop, was silent | rewritten |
| `clock.c` | drew its rim as 120 short lines | rewritten |
| `vi.asm`, `sleep.asm` | printed letter by letter; `vi` had its own error texts | rewritten |
| `mandel.asm`, `cplot.c`, `date.asm`, `play.asm`, `cecho.c` | nothing | as they are |
| `shapes`, `sprites`, `spin`, `splash`, `swarm.c`, `carols.c`, `xmas.c`, `sh.asm` and the tools in C | nothing; written for the newer features | as they are |
| `hello-world`, `hello.c`, `lorem`, `dots`, `scroll`, `rscroll`, `wheel`, `beep`, `ticks`, `echo` | simple on purpose, one feature each | left alone |

## What Changes

- The seven programs above use the memory manager, FOVAL, PRINT, MFILL, the interval timer, the sound device and SYSERRT.
- `ttt` and `snake` have sound. `ttt` shows the score as soon as a game is over. `orbits` has frames of equal length.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tic-tac-toe`, `snake-game`: sounds, and when the score shows.
- `three-body-orbits`: the pace.

## Impact

The seven programs, tests in `crates/computer` and `crates/examples`, `docs/backlog.md`, `docs/review/memory.md`, the slides `examples`, `vi`, `glance` and `next`, ADR 0148.
