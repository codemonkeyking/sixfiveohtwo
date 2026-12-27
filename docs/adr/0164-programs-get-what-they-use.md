# 164. Programs get only what they use of a library

Date: 2026-12-27

## Status

Accepted

## Context

A C program held all of `crt.asm` and of each library whose header it included: `hello.c` was 5,314 bytes, of which 60 were its own. And `asm` read those 3,500 lines twice at every build, most of them comments. That was 328 of the 337 million cycles from `hello.c` to its image, a second on a recent Mac.

## Decision

- **`.need a b`** in both assemblers. The lines after it, up to the next one or `.endneed`, belong to the program only when an instruction or a `.byte` above has used one of the names and none of them was defined. A branch does not count, as it cannot reach far. Pass 1 decides, and pass 2 repeats it. The names have to be used above, so a library comes after what uses it. Rejected: an object format with a linker, which is much more to write and to load; and going round until nothing changes, which reads everything more often.
- **The library is packed from its sources.** `examples/src/lib/*.asm` has the comments. `make tools` leaves them out, puts each routine behind a `.need`, those that branch to each other or call each other in a circle together, and callers before what they call. `examples/lib/mcc/*.asm` are the results, which are committed, and a test compares them.
- **`crt.asm` is split.** `start.asm` has the startup and the names and is still the first include. The helpers are the last one.
- **The buffers of the streams, 1,088 bytes, are there only when a program calls `fopen`.**
- **What reads is faster.** `fread` copies a block at a time. `asm` takes a line whole when it has no quote or comment. `cpp` looks for a macro with `memchr`, which is new in `<string.h>`, as is `strcspn`. The string routines keep their pointers in place for a page.
- **`MCFAR` makes a plain call when the segment stays the same.** It kept three bytes a call in page `$0300` for all of them, and 86 calls inside one another ran over the page.

## Consequences

- `hello.c` is 638 bytes and builds in 72 million cycles, a fifth. `xmas` builds in two thirds of the time.
- `cc`, `run` and `make` are a third to a half smaller, and every C program is smaller by what it does not use.
- An assembly source may put its own routines behind `.need`.
- A routine that falls into the next one, or a table that is reached by adding to another label, has to stay in one group. The packer keeps lines together until a `RTS`, `JMP` or data ends them. Who writes a library routine has to end it so.
