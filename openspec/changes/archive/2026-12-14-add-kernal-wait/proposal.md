# Proposal

## Why

A C snake game ([add-c-snake](../add-c-snake/proposal.md)) has to move one step every fraction of a second. The kernal has no delay: `k_frame()` shows the page and catches the clock up, but it never waits. A busy loop in C would tie game speed to what cc65 emits. The machine is paced by CPU cycles ([cpu-clock](../../specs/cpu-clock/spec.md)), so a kernal routine that burns a fixed number of cycles gives a stable wall-time delay.

The other things snake needs are there already: `KEYLAT` latches arrow keys (`$08`, `$15`, `$10`, `$0E`) at each BRK, `k_plot`/`k_setcol`/`k_chrout` draw a cell, `k_rnd` places food, and `k_cls` clears the page. Reading a glyph back from the screen is not needed, because the game keeps its own occupancy grid. So WAIT is the only missing routine.

## What Changes

- New kernal entry **WAIT** at `$FCA8` (the Apple ][ WAIT address): JSR with A = jiffies (1/60 s at the 1,023,000 Hz default, 17050 cycles each) and it returns after that many cycles. A = 0 returns at once. It writes no memory, and it keeps X and Y.
- `include/kernal.asm` names it `KWAIT`.
- `include/go65.h` and `lib/go65/kernal.s` add `void __fastcall__ k_wait(unsigned char jiffies)`.
- ADR 0072, `docs/c.md`, and the deck `kernal`/`kcall`/`glance` slides list the new entry.

## Capabilities

### New Capabilities
- `kernal-timing`: kernal WAIT delays a fixed number of jiffies, counted in CPU cycles.

### Modified Capabilities
- `kernal-text`: the shared include names `KWAIT`.
- `c-runtime`: `go65.h` binds `k_wait`.

## Impact

- `rom/kernal.asm` (new code at `$FCA8`, which must not overlap the `$F800` block or RDKEY at `$FD0C`), `rom/firmware_test.go`.
- `include/kernal.asm`, `include/go65.h`, `lib/go65/kernal.s`, `internal/cc/testdata/kernal.c`.
- Kernal and C feature files, ADR index, AGENTS.md ADR list, deck slides.
