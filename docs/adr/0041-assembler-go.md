# 41. Assembler GO after encode

Date: 2026-12-09

## Status

Accepted; Node assembler superseded by ADR 0042

## Context

ADR 0025 says `assemble.js` writes RAM and does not import `monitor.js`. Host GO is `callFromMemory` in `cpu.js`. Tests and `load.js` had to GO after assemble because source could not name the run.

## Decision

A `GO` or `GO <addr>` line in host assembly emits no bytes. After a successful encode, the assembler calls `callFromMemory` from that address (else the last origin, else `$0C00`). A failed assemble does not execute. The assembler may import `cpu.js` / `internal/cpu`. It still MUST NOT import the monitor.

## Consequences

- Source with no `GO` line still only writes memory.
- Monitor `G` / `addrG` stay in `rom/monitor.asm`.
- Node `assemble.js` and Go `internal/assemble` share the directive.
