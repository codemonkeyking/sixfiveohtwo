# 45. CPU store hook for memory-mapped devices

Date: 2026-12-09

## Status

Accepted

## Context

Instruction stores wrote `CPU.Memory` directly. A display device cannot see STA into glyph RAM without the processor importing the display package, which would break the rule that `internal/cpu` does not depend on the host.

## Decision

`cpu.Store` writes a byte and, when set, calls `CPU.OnStore`. STA, STX, STY, and read-modify-write memory updates use `Store`. Assembler loads, tests that poke `Memory`, and the stack (`PHA`) do not. The computer wires `OnStore` to devices. The processor still does not import display, clock, or the monitor.

## Consequences

- Mapped video RAM can dirty a display without polling.
- A missed `Memory[` assignment in an opcode store skips the device; tests cover STA absolute.
