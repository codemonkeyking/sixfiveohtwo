# 174. Large frames, longer names and structs by value

Date: 2026-12-27

## Status

Accepted

## Context

`mcc` reached every variable with an 8-bit offset from the frame pointer, so a function had 250 bytes of them. Its names had slots of 16 bytes. Structs did not go by value ([ADR 0089](0089-mini-c-types-and-data.md)), and mistakes that other compilers warn of were silent.

## Decision

- **Large locals lie below the frame.** An array or struct of over 64 bytes does not count to the 250. Its address is the frame pointer minus a constant of 16 bits. All others stay as short as they were.
- **A second name for the prologue.** The room for large locals is known only at the end of a function, so it calls `EN_name`. That is `MCENTER` for most functions, and a routine behind the function if there are large ones. A `goto` or `case` past a declaration thus finds the room as well. `MCENTER` moved to `start.asm`, as the name must be known by then.
- **1,024 bytes for large ones.** The soft stack has 2,048, and nothing checks it: a check in each call would cost all programs.
- **The values of a local array or struct are data that is copied**, and no longer an instruction for each byte. They may be addresses now.
- **A struct argument is pushed whole. A result is its address**, which may be in the frame that has just ended. The caller copies it before anything else is pushed, and from its end, since the two may overlap. For `f().x` it goes to a hidden variable first. So whatever interrupts a C program must not use its soft stack.
- **Names have 31 characters**, as C89 asks for, in slots of 32 bytes. Rejected: a pool of long names, which would need no more room but a second way to store one.
- **A byte of hash for each name in main memory.** Longer slots made the search slower, and with the hash it copies hardly any name that is not the right one.
- **Three warnings**, with the simplest rules that say nothing wrong of the examples: a function whose end is reached, by following the statements and not the values; a local that no expression names; a constant that is cut. Only `exit` is known not to return.

## Consequences

- `mcc` takes 23% to 36% fewer cycles for the examples, and half for itself.
- Its image is 2,124 bytes larger. It has 254 functions at most itself, so the names' accessors are macros now.
- The warnings found one unused variable, in `make.c`.
- Deep recursion with large locals runs into the shell's memory without a word.
