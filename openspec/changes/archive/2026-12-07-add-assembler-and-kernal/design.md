# Design

## Context

See proposal.md Why. `cpu.js` executes bytes and GO; it does not parse mnemonics. `examples/lorem.js` calls `writeString`. Palette is `$E000`–`$E03F`, so C64 `$E000` KERNAL cannot be used. Vectors are `$FFFA`–`$FFFF`. Coverage still targets `cpu.js` / `cpu/*` / `index.js`.

## Goals / Non-Goals

**Goals:**
- `assemble(cpu, source)` two-pass into RAM
- Kernal source assembled to `$F800` with `$FFD2` CHROUT
- Lorem as `.asm` + host runner

**Non-Goals:**
- ca65/Kick Assembler file compatibility
- 65C02, linking, relocatable objects
- Typing assembly at the `*` monitor
- Moving the RGBA table
- Nested macros, `.include` beyond assembling two files in the runner

## Decisions

### Host assembler, not cpu.js

`assemble.js` owns mnemonics, origin, labels, macros. It does not import `monitor.js`. Opcode bytes are a table of implemented NMOS encodings (LDA `#` is `$A9`). Alternative: export the execute `Map` from `cpu.js` — rejected; handler rows are not a public assembler API.

### Two-pass, throw before write

Pass 1: expand macros, record labels. Pass 2: encode. If any line fails, throw and leave `cpu.memory` unchanged (assemble into a buffer, then copy). Alternative: stream into RAM — rejected; partial programs are hard to test.

### Syntax

`* = $0C00` or `.org $0C00`. `label:`. `;` comments. `.byte`, `.text`. `.macro name args` / `.endmacro`. Mnemonics case-insensitive. Operands: `$` hex, decimal, `#`, `zp,X`, `abs,Y`, `(ind,X)`, `(ind),Y`, `A`. Labels in branches/jumps. No expression parser beyond `label+n` and `<`/`>` low/high byte.

### Kernal at $F800, CHROUT at $FFD2

Code origin `$F800`. `$FFD2` is `JMP chrout`. Cursor `$24`/`$25`, color `$26`. CHROUT writes glyph+color, advances, wraps at 80, stops at row 24 (RTS without write). `$FDED` may JMP the same routine (Apple COUT). Alternative: `$E000` kernal — rejected; palette lives there. Alternative: host `writeString` from 6502 via BRK — rejected; user asked for JSR subroutines.

### Lorem runner

`examples/lorem.js` reads `kernal.asm` and `lorem.asm`, `assemble`s both, `initPalette`, `runFromMemory($0C00)`, `formatTextPage`. Lorem uses a `.macro` for palette setup. Per-glyph fg only when bg is 0, matching current behavior.

### ADR 0025

Records host assembler + high-memory kernal vs assembling in the monitor or folding text I/O into `cpu.js`.

## Risks / Trade-offs

- [Opcode table drifts from cpu.js] → Unit test: assemble `LDA #$42` equals `[0xa9, 0x42]`; missing-opcode catalog stays the legal set.
- [CHROUT too slow for 1920 cells] → Acceptable for the example; no cycle budget in the spec.
- [Undefined forward label] → Two-pass; throw if still missing after pass 1.

## Migration Plan

Ship with `npm test`, lint, BDD, audit. Rollback is previous `main`. `writeString` remains for host tests.

## Open Questions

None.
