# 177. Assembly and interrupt handlers in C programs

Date: 2026-12-27

## Status

Accepted

## Context

A C program could use assembly only from `/lib/mcc`. An inner loop that `mcc` makes too slow had no other place, and `six.h` said that interrupt handlers cannot be written in C.

## Decision

- **`#include "name.asm"` adds a file of the program.** `cpp` passes the line on with the path as it is from the source, and `mcc` writes an `.include` after the program's code and before the libraries, so that the file gets what it uses of them. There is no linker, and none is needed. `cpp` puts the file on its list, so `cc -u` and the shell see an edit.
- **A prototype is the interface**, with the calling convention that the library has always had. Zero page `$D8`–`$FF` is for such files.
- `.i` and `.asm` have to be in the directory of the source, as `cc` and `run` put them. The host's compiler now does the same.
- **`<irq.h>` calls a C function from the timer.** Its handler keeps the registers and `$C0`–`$D7`, and gives the function a soft stack of its own, the page at `$C800`. The program's cannot be shared: a struct that a function returned may lie below it ([ADR 0174](0174-frames-names-and-structs-by-value.md)), and a tick may fall between the two bytes of `MCSP`.
- What the handler does not keep it forbids: the high word of a `long`, the jump that a function pointer patches, and the state of the libraries, the kernal and the memory manager. Keeping all of it would cost every tick.
- **The search of `rails` is in assembly**, with the results of the one in C.
- Rejected: `asm("...")` in a function. `mcc` would have to say what a line may change, and a file has comments, labels and a profile of its own.

## Consequences

- The search takes 260,000 cycles instead of 2.2 million.
- An edit of a file that the assembly itself includes is not seen by `cc -u`.
- A mistake in the assembly is told by `asm`, with the name and line of the file.
- A host build no longer fails when `mcc` only warns, which it did since ADR 0174.
