# 166. A heap for C behind the program, and the standard streams

Date: 2026-12-27

## Status

Accepted

## Context

With cc65 went `malloc`, `fgets`, `stdin` and more ([ADR 0159](0159-no-more-cc65.md)). A library routine costs a program nothing until it is used now ([ADR 0164](0164-programs-get-what-they-use.md)), so there is no reason to leave them out.

## Decision

- **The heap is what is free behind the globals**, up to the resident shell at `$BB00`, or to the overlay window at `$7800` in a program with segments. `mcc` writes its bounds as `MCHEAP` and `MCHLIM`. A program that is not linked with `malloc` has no heap and pays nothing.
- **Blocks lie one behind the other**, each with its length in two bytes, whose bit 0 is set while it is in use. `malloc` takes the first free block that is long enough, joins free neighbors on its way, and gives back what is over. `free` only clears the bit. Rejected: a list of free blocks, which is faster with many blocks but needs more code, and room for a pointer in each.
- **`stdin` is `/dev/stdin`, opened when it is first used.** A return reads as `\n`.
- **`stdout` and `stderr` have no buffer and no handle**: they are records with a mode of their own, and their bytes go where `printf` writes, so both keep their order. `stderr` holds back a redirect for each byte ([ADR 0077](0077-dev-standard-streams.md)).
- **`stdin`, `stdout`, `stderr`, `EOF` and `getc` are macros** in `stdio.def`, which `cpp` reads as it reads `six.def`.

## Consequences

- Nothing stops a program from writing past a block, or from freeing twice.
- `malloc` takes longer the more blocks there are, some 150 cycles for each.
- `mcstdin`, `mcstdout` and `mcstderr` are names of functions that a program must not use.
