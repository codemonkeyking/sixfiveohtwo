# 25. Host assembler and high-memory text kernal

Date: 2026-12-07

## Status

Accepted

## Context

Programs were entered as hex. Lorem Ipsum used host `writeString`. C64 KERNAL sits at `$E000`, which this map already uses for the RGBA palette. Apple IIe monitor routines live in high ROM. The processor must stay free of the REPL and of source parsing.

## Decision

Add `assemble.js` as a two-pass host assembler (origin, labels, macros, implemented NMOS opcodes). It writes RAM and does not import `monitor.js`. Text subroutines assemble to `$F800`–`$FFEF` with CHROUT at `$FFD2` (and COUT at `$FDED`). Cursor is `$24`/`$25`, packed color `$26`. User programs stay at `$0C00`. `examples/lorem.asm` JSRs CHROUT; `examples/lorem.js` only assembles, `initPalette`, GO, and prints. Raise GO’s step limit so a full 80×24 fill can return.

## Consequences

- Palette `$E000` stayed unused by that first kernal image; SETPAL in ADR 0038 writes one slot.
- Vectors `$FFFA`–`$FFFF` are not kernal code.
- The `*` monitor still does not assemble source.
