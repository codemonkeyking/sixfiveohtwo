# Design

## Context

`cpu.js` decodes a byte buffer, and only `$A9` (`LDA` immediate) is implemented. Decode rejects the whole buffer before any write. Each accepted instruction is then stored at the program counter, applied, and the program counter advances by 2 with 16-bit wrap. `createCpu` has no cycle field. `formatState` prints `A`, `N`, `Z`, and `PC`. See proposal.md for why zero-page transfer and a cycle total are in scope. The behavior contracts are `specs/zero-page-load-store/spec.md` and `specs/instruction-cycles/spec.md`.

## Goals / Non-Goals

**Goals:**

- Add `$85` and `$A5` through the same decode-then-commit path as `$A9`.
- Keep opcode size, cycle cost, and effect in one table so the next opcode is a new row.
- Expose one running total, `cpu.cycles`, and print it as `CYC=` in decimal.

**Non-Goals:**

- A trace of cycles per instruction, page-cross penalties, or a cycle-by-cycle bus.
- Any opcode or addressing mode other than the three rows below.
- Changing hex parsing or the REPL control flow.

## Decisions

### One opcode table

Replace the `$A9` branch in `decode` with a table keyed by opcode. Each row has `bytes`, `cycles`, and `execute(cpu, operand)`.

| Opcode | Instruction | Bytes | Cycles | Effect |
| --- | --- | --- | --- | --- |
| `$A9` | `LDA` immediate | 2 | 2 | Set `A` from the operand. Set `N` and `Z`. |
| `$A5` | `LDA` zero page | 2 | 3 | Set `A` from `memory[operand]`. Set `N` and `Z`. |
| `$85` | `STA` zero page | 2 | 3 | Write `A` to `memory[operand]`. Leave `N` and `Z` alone. |

The operand for every current row is one byte, so the zero-page address is that byte (`$0000`–`$00FF`). `LDA` immediate and `LDA` zero page share the flag update; `STA` does not call it.

An unknown opcode still throws `unimplemented opcode $XX` before any commit. A missing operand throws `incomplete LDA #oper (A9 needs an operand byte)`, `incomplete LDA zero page (A5 needs an operand byte)`, or `incomplete STA zero page (85 needs an operand byte)`.

Alternative considered: a separate cycle list beside the existing `if`. That splits the cost from the instruction and is what the next opcode would have to remember to update.

### Commit order

For each decoded instruction, in order:

1. Write the opcode at `pc` and the operand at `pc + 1`, both wrapped to 16 bits.
2. Run `execute`. It may read or write zero page, so it sees the bytes just stored.
3. Add `cycles` to `cpu.cycles`.
4. Advance `pc` by `bytes`, wrapped to 16 bits.

This is why `STA $00` at `pc` `$FFFF` leaves memory `$0000` holding the accumulator: the operand byte is stored first, then the zero-page write replaces it. The same order applies to a zero-page read.

Alternative considered: operate on a fetched operand before touching memory. That disagrees with the store-at-end-of-memory scenario, which requires the accumulator to win at `$0000`.

### Cumulative total on the processor

`createCpu` sets `cycles` to `0`. Only the commit loop adds costs, so a thrown decode leaves `cycles` and every other field as they were. The total is a JavaScript number. These costs are small and the field is a sum, not a timestamp.

`formatState` appends the total to the existing line:

`A=$00 N=0 Z=1 PC=$0002 CYC=2`

`CYC` is decimal so it is not mistaken for the carry flag or a hex address.

Alternative considered: remember only the last instruction's cost. The spec requires the total to survive a later `executeBytes` call (`2 + 3 + 3 = 8`).

### Tests follow the two existing layers

`node:test` covers the table: flag preservation, both ends of the zero page, the `$FFFF` store, missing operands, an unimplemented opcode, each cycle cost, and accumulation across two `executeBytes` calls. Update the current `formatState` assertion to the new line.

Cucumber covers the conceptual round trip: `A9 42 85 10 A9 00 A5 10` yields accumulator `$42`, memory `$0010` holding `$42`, and `CYC=10` (`2 + 3 + 2 + 3`). Add `@cucumber/cucumber`, `features/zero-page-load-store.feature`, step definitions that call `createCpu` and `executeBytes`, and `npm run test:bdd`. ADR 0004 already selects Cucumber, so this does not need a new test-stack ADR.

Adding `cycles` to the processor object is a public state change. Record it as ADR 0005 in the same implementation change, and add a row to `docs/adr/README.md`.

## Risks / Trade-offs

- [A zero-page address that overlaps the instruction reads or overwrites those bytes] → Commit order is specified, and the `$FFFF` / `$00` case locks it in. Do not fetch the zero-page byte before storing the instruction.
- [Later opcodes with a different length will not fit a hard-coded `+ 2`] → The table's `bytes` field is what advances `pc` and what decode consumes.
- [`formatState` snapshots change] → One existing unit test asserts the old line. Update it in the same change. No other caller formats state.

## Migration Plan

No data migration. The REPL picks up `CYC` on the next run. Revert the change to restore the previous instruction set and state line.
