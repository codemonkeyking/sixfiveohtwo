# Proposal

## Why

A program can wait only by burning cycles (kernal WAIT, ADR 0072) or by drawing BRK frames, and it cannot count time while it does other work. The processor has an opt-in hardware BRK (ADR 0079) but no IRQ, and nothing in the machine can raise one. This is PR 9 (D3) of the host-services inventory.

## What Changes

- The processor takes a maskable IRQ: a device can hold an IRQ line, and the 6502 interrupt sequence runs through `$FFFE`.
- A timer takes I/O slot `$0890`: a period in cycles, a 16-bit tick count, an expired flag, an optional IRQ, and a handler vector.
- A store to the timer's halt register stops the processor until the next tick, so a program sleeps without a polling loop. The host paces and repaints the screen at each halt.
- ROM gains an IRQ handler and the `$FFFE` vector. It jumps through the timer's vector register, because programs cannot write `$FFFE`.
- The timer stops when a shell program or a monitor GO ends.
- A `/bin/sleep` command and a `ticks.asm` IRQ example.

BRK stays a one-byte stop, and WAIT keeps its cycle counts. NMI, a second timer, IRQs from other devices, and interrupt handlers written in C are out of scope.

## Capabilities

### New Capabilities

- `irq`: how the processor takes, masks and returns from a maskable interrupt, and how ROM passes it to a program.
- `interval-timer`: the timer's registers, ticks, IRQ, halt and lifetime.

### Modified Capabilities

- `os-shell`: adds the `sleep` command.

## Impact

`internal/cpu/opcode` (public CPU API), `internal/computer`, `internal/monitor`, `cmd/go65`, `rom/monext.asm`, `include/kernal.asm`, `include/go65.h`, `examples/`, a new ADR, `docs/memory-map.md`, `docs/hardware.md`, and the deck. About 20 bytes of free ROM are used.
