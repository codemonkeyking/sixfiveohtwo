# 48. Pin NMOS instruction cycles to the masswerk MOS tables

Date: 2026-12-10

## Status

Accepted

## Context

ADR 0005 records a cumulative instruction cycle total. Legal opcode rows already used MOS 6502 costs, including page-cross extras on indexed reads and taken/page extras on relative branches, matching https://www.masswerk.at/6502/6502_instruction_set.html. That match lived only in scattered rows. A later edit could drift. 65C02 extra cycles and undocumented timings are out of scope.

## Decision

The masswerk NMOS cycle columns are the source of truth for the 151 legal documented opcodes: base cost, `*` (+1 when an indexed read crosses a page), and `**` (+1 if a branch is taken, +2 if it is taken to another page). Stores and RMW abs,X do not add a page-cross extra. JMP indirect stays 5 cycles with the NMOS same-page vector wrap. The total remains a sum of instruction costs, not a bus trace. Tests embed that table; they do not fetch the page.

## Consequences

- A new legal opcode must copy its masswerk NMOS cycle cell into the row and the frozen test table.
- 65C02 and undocumented encodings stay unimplemented and untimed.
- BRK still adds 7 cycles even without an interrupt frame.
