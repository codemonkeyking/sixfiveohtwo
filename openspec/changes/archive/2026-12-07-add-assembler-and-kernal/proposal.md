# Proposal

## Why

Lorem Ipsum is written from host JavaScript (`writeString`). There is no assembler, so programs cannot use labels, origin, or macros, and screen writes cannot live in high memory the way C64 KERNAL / Apple IIe monitor routines do.

## What Changes

- Add a host 6502 assembler (`assemble`) with two-pass labels, `* =` / `.org` origin, `.byte` / `.text`, comments, and `.macro` / `.endmacro`.
- Emit only legal NMOS opcodes this simulator implements. Unknown mnemonics and undefined labels throw without writing memory.
- Load text subroutines in high memory (`$F800`–`$FFEF`): CHROUT-style glyph write, cursor, packed color. Jump table near `$FFD2` (C64-like), not over `$FFFA`–`$FFFF` vectors. Palette stays at `$E000`.
- Replace `examples/lorem.js` body with assembled `examples/lorem.asm` that JSR those routines. Host runner still `initPalette`, GO, and `formatTextPage`.
- ADR 0025: assembler and kernal stay out of `cpu.js`.

## Capabilities

### New Capabilities

- `assembler`: Host two-pass assemble of origin, labels, macros, and implemented 6502 instructions into RAM.
- `kernal-text`: High-memory text subroutines (CHROUT / cursor / color) callable with JSR.

### Modified Capabilities

- `text-display`: Lorem example is assembled 6502, not host `writeString` loops.
- `character-memory`: Reserve `$F800`–`$FFEF` for kernal text; zp cursor bytes; `$0C00` remains program load.
- `project-readme`: Name `assemble.js`, kernal source, and `examples/lorem.asm`.

## Impact

- New `assemble.js`, `examples/kernal.asm`, `examples/lorem.asm`; `examples/lorem.js` becomes a runner.
- Lint assembler and examples. Unit tests for assemble/macros/labels; BDD for assemble-then-GO.
- No new npm dependency.
