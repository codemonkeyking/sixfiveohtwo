# 79. An opt-in hardware BRK

Date: 2026-12-15

## Status

Accepted

## Context

[ADR 0009](0009-stack-rts-brk-and-go.md) made BRK a one-byte stop so GO, the monitor, the shell, and kernal-style programs can end a run or a frame without an interrupt vector. A 6502 program therefore cannot install a BRK handler, and the Klaus Dormann functional test needed its own `hardwareBRK` helper to run (finding R-07 of the repository review).

## Decision

`CPU` gets a `HardwareBRK` field, off by default. When it is on, BRK (`$00`) does what an NMOS 6502 does: it pushes PC+2 (high byte, then low), pushes the status with B and bit 5 set, sets I, and loads PC from `$FFFE`/`$FFFF`. It costs 7 cycles either way. `RunFromMemory` does not report a `brk` stop in this mode, so RTI returns to the program. With the field off, BRK still advances PC by one and touches nothing else.

Nothing in the product sets the field. The functional test turns it on in place of its own helper.

## Consequences

- Existing behavior, the monitor, the shell, and the examples do not change.
- A host that wants interrupt-style programs sets `HardwareBRK` and puts a handler address at `$FFFE`. The ROM region is read-only (ADR 0064), so such a vector must be part of the firmware or a bank-mapped load.
- IRQ and NMI are still not modeled.
