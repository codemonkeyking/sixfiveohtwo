# Design

## Context

See proposal.md. Each opcode row has a base `Cycles` added in `applyInstruction`. Indexed reads call `AbsoluteIndexed(..., extraOnCross true)` to add 1. Stores and RMW pass false. `Branch` adds 1 if taken and 1 more on a page cross. ADR 0005 already says the total is instruction costs, not a bus trace. Inspection against masswerk’s NMOS columns found those row numbers already match; JMP ($xxFF) stays 5 with `ReadWordSamePage`.

## Goals / Non-Goals

**Goals:**

- One frozen table of 151 legal opcodes: base cycles, whether `*` extra applies, whether `**` branch extras apply.
- A test that `Lookup(op).Cycles` equals the table, plus execute checks for `*` / `**` / no-extra stores and RMW.
- README + ADR 0048 name masswerk as the NMOS cycle source.

**Non-Goals:**

- Cycle-accurate φ2 / bus traces, decimal-mode extra work (NMOS ADC/SBC cycle counts are the same in D), 65C02 extras, undocumented opcode timings, fixing BRK’s missing interrupt sequence.

## Decisions

1. **Embed a Go table in `internal/cpu`, not fetch masswerk at test time.** The page is the human reference; the test must not need the network. **Alternative:** scrape HTML in CI — flaky and against “stdlib only unless ADR.”

2. **Keep extras in helpers, not a second Cycles field.** `*` is `extraOnCross`; `**` is `Branch`. The table records expected base plus flags so a wrong `true` on STA abs,X fails.

3. **Fix rows only if the table disagrees.** Expected outcome: test passes with no opcode edits. If not, change the row to match masswerk NMOS, not the other way around.

## Risks / Trade-offs

- [Table and masswerk diverge later] → ADR cites the URL; do not scrape. Update the table only with a documented MOS/masswerk change.
- [BRK 7 vs no stack push] → Spec already bills 7; interrupt sequence is a separate change.

## Migration Plan

Add test + README + ADR. Rollback is revert. Clock Hertz unchanged.
