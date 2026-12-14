# Design

## Context

The clock sleeps so wall time keeps up with the cycle total, and it only checks at BRK and at the end of a run (see proposal.md, Why). So a routine that spends a known number of cycles is a known wall-time delay at the default rate, and it scales with `-hz` like everything else. The kernal ROM is packed: the `$F800` block runs up to RDKEY at `$FD0C`, COUT sits at `$FDED`, and `$FE00`–`$FFAF` is full of math.

## Goals / Non-Goals

**Goals:** a cycle-counted delay in jiffies, with a binding for asm and C.

**Non-Goals:** a readable jiffy counter or a host timer; interrupts; a delay that ignores `-hz`. WAIT does not show the page or latch keys. That stays `BRK` / `k_frame()`.

## Decisions

- **Address `$FCA8`.** It is where the Apple ][ WAIT lives, so it is easy to remember. It must fall in the gap between the end of the `$F800` block and `$FD0C`. If that block already reaches `$FCA8`, put WAIT at the first free address below `$FD0C` that fits, and fix the address in the spec, include, and ADR before writing code. A firmware test pins that the code does not overlap.
- **Unit is the jiffy, 17050 cycles.** 1/60 s is the usual unit for games. One byte gives up to 4.25 s. Using milliseconds would need 16 bits, and that is awkward from asm.
- **Shape.** Keep X and Y on the stack, and run an outer loop of n jiffies. Each jiffy is a fixed inner loop (a 16-bit X/Y countdown, then a short pad) that sums to exactly 17050 cycles. Count the cycles from the masswerk NMOS table (ADR 0048), and remember branches that cross a page cost one more. Align the inner loop so it does not cross a page, or count that cycle. The spec allows a 64-cycle overhead budget.
- **A = 0 returns at once** rather than meaning 256, as it does on the Apple. Zero means no delay, which is what C callers expect from `k_wait(0)`.
- **No zero page.** Registers and stack only, so the C state at `$C0`–`$FF` and the kernal scratch stay as they were.
- **C binding.** `_k_wait: jsr KWAIT; rts` takes A from the `__fastcall__` argument. It is listed beside `k_rnd` in `go65.h`.

## Risks / Trade-offs

- [The `$F800` block may already cover `$FCA8`] → the fallback above, decided before any code is written.
- [Busy-wait holds the CPU] → that is fine on a single-program machine. A program that should react to keys mid-delay calls `k_frame()` between short waits.
- [`-hz` changes wall speed] → intended, and the same as every other cycle cost.
