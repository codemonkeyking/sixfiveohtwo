# Design

## Context

See proposal.md for motivation. Commands are parsed in `rom/monitor.asm`. Dumps and `R` print through `$FDED`. GO, save, load, and quit yield at `$F7F0` with `$28` set (`1`–`4`); `monitor.js` services both `handleLine` and the hosted pump. Opcode size lives on `opcodeRow` in `cpu/`; mnemonics live only in `assemble.js` encode maps. The monitor image must end at or before `$F7EF`. A 256-entry mnemonic table in ROM will not fit next to the current parser.

## Goals / Non-Goals

**Goals:**

- One decode table for execute and listing.
- Firmware parses `D`; the host formats and still emits through `COUT`.
- `L` and `addrD` stay load and examine.

**Non-Goals:**

- A 6502 mnemonic table in the monitor image.
- An assembler at the `*` prompt.
- 65C02 or undocumented encodings.
- Changing dump row layout.

## Decisions

1. **Command is `D addr` / `D start.end`.** `L` is load. A trailing `D` would steal examine of addresses such as `$800D`. Require a space after `D`, matching `G` / `S` / `L`.

2. **Yield request `$28 = 5`.** Firmware parses the address or range into `$29`–`$2C` (single address copies start into end), then `JSR YIELD`. The host calls `disassemble(cpu, start, end)`, then for each listing character sets `A` and runs `$FDED` until RTS so the glyph plane and `handleLine` COUT capture stay as for dump. Clear `$28` and resume. Mirror this in `handleLine` and `startSession`.

3. **`disassemble` on `cpu.js`.** Walk from `start` while the instruction start is inside the inclusive range (wrap like `rangeLength`). Do not call `execute`. Unknown opcodes and missing mnemonic/mode emit one `.BYTE $xx` row and advance one. Relative branches print the computed target (`BNE $0804`). Operand syntax matches the assembler (`LDA #$42`, `LDA ($10),Y`, `ASL A`, `JMP ($2000)`).

4. **Extend `opcodeRow` with `mnemonic` and `mode`.** Register them on every existing handler in `cpu/*.js`. Do not invert `assemble.js`; encode and listing would drift. Public API change is ADR 0036 plus the listing/yield split.

5. **Restore the operator shadow after listing.** Host-driven `COUT` mutates `A`, `PC`, and cycles the same way dump already does; `restore` already returns the operator view.

## Risks / Trade-offs

- [ROM still grows] → Parser only; no strings beyond dispatch. Keep the image-end test.
- [Yield 5 unknown on an old host] → Same as today: nonzero `$28` other than 1–4 is cleared and resumed; ship firmware and adapter together.
- [Opcode rows miss `mnemonic`/`mode`] → Unit-test that every map entry used by decode has both; listing falls back to `.BYTE` if either is missing.
- [COUT from the host is slower than ROM print] → Listings are short; correctness and map size win.

## Migration Plan

Additive. No data to migrate. Rollback is revert the change; `$28 = 5` is unused today.

## Open Questions

None.
