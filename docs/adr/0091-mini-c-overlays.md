# 91. Mini-C code overlays and fused helpers

Date: 2026-12-19

## Status

Accepted. [ADR 0130](0130-segments-in-the-image-file.md) raises the limit on segments and keeps those above 5 in the image file.

## Context

[ADR 0090](0090-mini-c-self-hosting-groundwork.md) ended with `mcc` compiling its own source into about 84,800 bytes, 1.8 times the 47,104 bytes between `$0800` and `$C800`. The soft-stack code generator pushes and pops around every operator and loads every constant and variable in four to six instructions, so the output is large; and even a denser `mcc` has about 5 KB of strings, 6.5 KB of globals and the library to carry. The machine has 192 KB of aux memory that a program can reach through the memory manager. The choices were denser code alone (about 20 KB short), a bytecode back end (an interpreter and a second code generator, and no longer assembly), splitting `mcc` into passes (a new intermediate format for a one-pass compiler), or code in aux banks.

## Decision

- **Fused helpers.** `gen.c` holds one pending operand (a constant, a global or a local) instead of loading it at once. The next operation consumes it with one call: `MCPZ`, `MCPO`, `MCPB`, `MCPK` push a constant, `MCKB` and the `MCEQB`…`MCORB` wrappers apply a binary operator to a byte constant, `MCLDWG`/`MCLDBG` load a global, `MCLVW`/`MCLVB`/`MCSVW`/`MCSVB` load and store a local at a frame offset, and `MCJZ`/`MCJNZ` jump on the truth of a value. The helpers read their operands from the bytes after the `JSR` (`MCIW` fetches an inline word), and a taken jump discards the return address. Constants fold through `MCLOW`, `MCSEXT` and `MCDBL`. Every consumer or ender of an expression flushes the pending operand first. The estimated code of the self-compile fell from 74,800 to 52,700 bytes (30%), and every sample prints what it printed before.
- **Overlay window.** `mcc -overlay file.c` writes each function into one of at most four segments. A segment runs from a window at `$7800`–`$C7FF` (20 KB), stays in aux memory while it is not running, and is copied in when a function in it is called. Segments 0–2 sit in bank 3 at offsets `$0000`, `$5000` and `$A000`, segment 3 in bank 2 at `$8000`. A segment closes when its estimated size passes 20,000 bytes (`-segsize n` overrides that, for tests), and a function whose estimate passes 26,000 bytes is refused with `function too large for an overlay`. The resident part holds `crt.asm`, the libraries, the strings, the file-scope data and the stream area, from `$0800` up, and a program whose globals reach the window stops at startup with a message.
- **Far calls.** A call into another segment is `JSR MCFAR` followed by the callee's address and segment (`FSEG_name`; `$FF` means resident). `MCFAR` keeps A, pushes the return address and the caller's segment on the hardware stack, loads the callee's segment when it is not the one in the window, calls it, and loads the caller's segment back before it returns. A call inside a segment is a plain `JSR`.
- **Assembler.** `.overlay n` assembles what follows at the window address and returns the bytes as segment `n`; a bare `.overlay` or `* =` returns to main memory. `assemble.AssembleOverlays` returns the segments; the older entry points refuse a source that has any. Errors: `overlay n exceeds the window`, `the program passes the overlay window at $7800`.
- **Loader.** `osfs` writes every segment to its slot through a `PutBank` hook after the firmware and OS-memory checks, so a load that fails leaves the store alone. `OverlaySlot(n)` is shared by the loader and `crt.asm`.
- **Aux layout for `mcc`.** The string pool moved to bank 2 `[0, $2000)` (8 KiB, down from 64 KiB), macro text to bank 2 `[$2000, $3000)` and the name tables to `$3000`–`$7900`, all below the segment in bank 2. The function table gave up its parameter types to bank 2, and the limits are now 192 functions and globals and 112 macros, so the cc65-built `mcc` still fits `$C800`.
- **The self-compile runs.** `mcc -overlay stage/bin/mcc.c` writes four segments; the result loads and runs, and compiles all 14 samples to assembly byte-identical to the cc65-built `mcc`. Compiling the 19-line `hello.c` loads a segment about 4,300 times.

## Consequences

- A program of any size fits as long as no function passes the window and the resident part (library, strings, globals) stays below `$7800`. The cost is a segment copy on each call that crosses segments; reordering functions so callers sit next to callees would cut the 4,300 loads, and is left for later.
- The window and the slots are fixed constants shared by the assembler, the loader and `crt.asm`; moving one means changing all three.
- The self-compile exposed two bugs, both fixed: a long shifted by an int read stale bits from `MCHI` as part of the count, and a call whose argument also called another function overwrote the callee's saved parameter types.
- Change 3 is next: the self-compiled `mcc` compiles itself, and the output is compared with its own source's output. A native assembler follows.
