# Design

## Context

Measured on `stage/bin/mcc.asm` (33,263 instructions): constants `LDA #lo; STA MCAC; LDA #hi; STA MCACH` are 2,499 sites and 20 KB; `JSR MCPUSH` 2,564 sites and 7.7 KB; truth test plus jump 673 sites and 6 KB; global address plus load 439 sites and 4.8 KB; local word load 392 sites and 4.3 KB. A pass that rewrites those idioms (applied to the text, as a size estimate only) takes the code from 74,700 to about 53,900 bytes. With strings, the library and the globals the program still needs about 67 KB. Aux memory is 3 banks of 64 KB, a block copy to main memory costs nothing in the simulator, and the memory manager takes a 16-bit length, so a whole segment moves in one command.

## Goals / Non-Goals

**Goals:** the self-compiled `mcc` loads and compiles `hello.c` identically; small programs are unchanged; no new dependency.

**Non-Goals:** a bytecode back end; splitting `mcc` into programs; optimizing for speed; overlays for programs that fit; fixed-point self-compile (next change).

## Decisions

- **Pending operand, not a second pass.** `mcc` writes text as it parses, so the generator holds one pending operand (zero, one, byte, 16-bit constant, string or global address, local variable) and the next emit either fuses with it or flushes it first. Every `g_*` that reads `MCAC` calls `g_flush` first. This keeps one pass and needs no buffer of output.
- **Helpers take inline operands.** A helper reads its operand from the bytes after the `JSR` (`JSR MCPK` then `.word value`) and returns past them. This is 5 bytes for a push of a constant against 11, at a cost of about 20 cycles a use, which the compiler can afford.
- **Fold the cast.** A byte constant followed by `MCLOW` (237 sites) is just the constant; folding it is a task of its own so it can be measured.
- **Jumps stay 16-bit.** `JSR MCJZ` then `.word L_n` replaces the test-and-branch pair; no relative-branch range analysis is needed.
- **Overlay unit is the function.** Functions are emitted in source order into the current segment. `mcc` estimates a function's size as 3 bytes a line and closes the segment when the estimate passes the window size; the assembler checks the real size and fails with `overlay N exceeds the window` if it is wrong. A function larger than the window is an error from `mcc`.
- **Layout.** Resident: `crt`, the libraries, the far-call manager, the string data, the globals and the stream area, from `$0800` up. Window: the top 20 KB below the soft stack, `$7800`–`$C7FF`, so the resident part has `$0800`–`$77FF` (28 KB). A program is resident-only when no segment is open, as today.
- **Far calls.** `JSR MCFAR`, `.word F_name`, `.byte FSEG_name`. `MCFAR` saves the caller's segment, loads the callee's if it is not the current one, calls it, and on return reloads the caller's segment before returning. A call to a function already defined in the same segment is a plain `JSR`; `FSEG_` constants are defined after each function, which the assembler already allows for immediates.
- **Overlay store.** Segment `n` is kept at bank 3 offset `$4000 + 16K * n` for `n` < 3, then bank 2 from `$6000`. `mcc` keeps its own data below those offsets: the string pool grows from 0 in bank 3 (limit lowered to `$4000`), the name tables in bank 2 move down and macro text shrinks to 4 KB.
- **Assembler contract.** `.overlay n` (n from 0) switches the origin to the window address `OVBASE` and sends the bytes to segment `n`; `.overlay` with no number or `* =` goes back to main memory. Labels in a segment resolve to window addresses, so symbols are global as before. `Assemble*` returns the segments with the origin; the OS applies them with a `PutBank` hook that the computer sets, in the same step as the main-memory check, so a failed load changes nothing.
- **Alternative: segments in files read at run time** was rejected: it needs a second assembler run at load, or a binary output step the shell does not have.

## Risks / Trade-offs

- [Thrash: the compiler calls lexer, parser and generator functions in a tight loop across segments] → Order functions so hot callers and callees share a segment (lexer and `getch` first, then parser, then generator), and count segment loads in a debug counter to tune the order; the copy is a single in-simulator block move.
- [`mcc` estimates sizes by lines] → The estimate overcounts by about a third, which only costs unused window space; the assembler check stops an undercount.
- [A pending operand not flushed before a label or call gives a wrong value] → Every label, jump and call flushes; a test compiles every sample both ways and compares output.
- [Overlay store clashes with a program's own use of banks 2 and 3] → Documented; `-overlay` is opt-in.
