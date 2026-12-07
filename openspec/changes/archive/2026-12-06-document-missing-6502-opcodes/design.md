# Design

## Context

`cpu.js` registers official opcodes on a handler object. Implemented today: `$00` BRK, `$10` BPL, `$18` CLC, `$30` BMI, `$38` SEC, `$50` BVC, `$60` RTS, `$65`/`$69`/`$6D` ADC, `$70` BVS, `$85`/`$8D` STA, `$90` BCC, `$A5`/`$A9`/`$AD` LDA, `$B0` BCS, `$B8` CLV, `$C5`/`$C9` CMP, `$D0` BNE, `$E5`/`$E9`/`$ED` SBC, `$EA` NOP, `$F0` BEQ. Unknown bytes throw and leave state unchanged. `docs/` currently holds ADRs only.

## Goals / Non-Goals

**Goals:**
- One markdown catalog a person can read by mnemonic
- A unit test that fails if the catalog drifts from `cpu.js` plus the legal NMOS set

**Non-Goals:**
- Implementing opcodes, 65C02, illegal opcodes, or cycle tables in the catalog
- Exporting the decode table from `cpu.js`
- An ADR (no runtime, API, or toolchain change)

## Decisions

### Catalog lives at `docs/missing-6502-opcodes.md`

Human-facing docs already sit under `docs/`. Alternative: comments in `cpu.js` — rejected because the list is long and would mix processor code with a gap inventory.

### Baseline is documented NMOS 6502 legal opcodes

Same CPU family as the handlers. 65C02 and undocumented encodings are out of scope unless a later change expands the CPU.

### Group by mnemonic; partial mnemonics list only remaining opcodes

Addressing-mode labels: `#`, `zp`, `zp,X`, `zp,Y`, `abs`, `abs,X`, `abs,Y`, `(ind,X)`, `(ind),Y`, `A`, `rel`, `ind` (JMP `$6C`). Opcode column as `$XX`.

Missing entire mnemonics: AND, ASL, BIT, CLD, CLI, CPX, CPY, DEC, DEX, DEY, EOR, INC, INX, INY, JMP, JSR, LDX, LDY, LSR, ORA, PHA, PHP, PLA, PLP, ROL, ROR, RTI, SED, SEI, STX, STY, TAX, TAY, TSX, TXA, TXS, TYA.

Partial:
- ADC: `$75` zp,X, `$7D` abs,X, `$79` abs,Y, `$61` (ind,X), `$71` (ind),Y
- CMP: `$D5` zp,X, `$CD` abs, `$DD` abs,X, `$D9` abs,Y, `$C1` (ind,X), `$D1` (ind),Y
- LDA: `$B5` zp,X, `$BD` abs,X, `$B9` abs,Y, `$A1` (ind,X), `$B1` (ind),Y
- SBC: `$F5` zp,X, `$FD` abs,X, `$F9` abs,Y, `$E1` (ind,X), `$F1` (ind),Y
- STA: `$95` zp,X, `$9D` abs,X, `$99` abs,Y, `$81` (ind,X), `$91` (ind),Y

### Drift check without exporting handlers

`test/missing-opcodes.test.js` holds the frozen legal opcode set. It reads the catalog for `$XX` in missing rows, probes `executeBytes` with padded dummy streams: unknown opcode throws; implemented legal opcodes do not. Assert documented missing = legal − implemented. `index.js` coverage is unchanged because the test does not start the session.

## Risks / Trade-offs

- [Legal-set transcription error] → Cross-check against a well-known NMOS opcode table while writing the doc; the unit test locks both lists together after that.
- [Probe length for 1–3 byte ops] → Pad with two extra `$00` bytes; only the opcode byte is under test for “implemented vs unknown.”
- [Catalog goes stale when opcodes are added] → The unit test fails until the matching rows are removed from the doc.

## Migration Plan

Add the markdown and test in one change. Rollback is delete those files.

## Open Questions
