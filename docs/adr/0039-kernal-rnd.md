# 39. Kernal RND

Date: 2026-12-08

## Status

Accepted

## Context

Programs that pick among empty cells (tic-tac-toe) need an 8-bit random. The jump table had three unused bytes at `$FFE4` before CLS. Host `Math.random` would keep chance off the 6502.

## Decision

RND at `$FFE4` updates a 16-bit xorshift seed at `$0C`/`$0D` and returns the low byte in A. A zero seed is set to 1 first so the generator cannot stick.

## Consequences

- `$FFE4` is a JMP in `$F800`–`$FFEF`.
- `examples/ttt.asm` JSRs RND after win/block when the computer needs an empty cell.
