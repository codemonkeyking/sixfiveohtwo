# 134. The Rust processor is a core and a bus

Date: 2026-12-24

## Status

Accepted. Extends ADR 0133.

## Context

In Go, `internal/computer` puts devices behind memory with four function fields on the CPU: `OnStore`, `MapLoad`, `MapStore` and `IRQ`. They hold the whole computer, and change the CPU's cycles, `Halted` and memory while an instruction runs. Rust does not allow that: the CPU would be borrowed twice.

## Decision

- **`Cpu` has two fields, `core` and `bus`.** `Core` holds registers, flags, cycles, `halted` and the 64KiB memory. `Bus` is a trait with `load`, `store` and `irq`, and each is given the core. Being separate fields, both can be used at once, without `unsafe` or `RefCell`. The defaults are plain memory and no IRQ. Rejected: closures over `Rc<RefCell<Computer>>`, which panic when a device touches the CPU; and collecting what devices do until the instruction ends, which changes the order.
- **The type is generic over the bus**, so plain memory costs no indirect call. A bus sees every store, so `OnStore` has no counterpart.
- **Devices see what they see in Go.** Operand bytes load before the instruction executes. During it the program counter is still at the instruction unless it jumps, and the base cycles are not yet counted, while a page-cross cycle is. A taken interrupt counts as an instruction for the limit, but does not end a slice.
- **`execute_bytes` and `disassemble` use main memory, not the bus**, as in Go.
- **A stop is an enum, `Stop`**, which prints Go's words. Errors are an enum with Go's texts.
- **The opcode table is a constant**, built by the compiler from the modules `registers`, `flags`, `branches`, `math` and `control`. A duplicate opcode stops the build. Go registers rows at start and panics.
- **The parity check** is two programs, `internal/parity/cputrace` and the example `cputrace` in `crates/cpu`, compared by `scripts/parity.sh`. They draw the same cases from a seeded generator: every opcode byte with 2,000 random states, all operands of ADC and SBC in both modes, byte streams, random programs with every stop and interrupts, listings, and the functional test one instruction at a time.

## Consequences

- About 1,150 lines without dependencies. The functional test takes 0.14 s in Rust and 0.35 s in Go (release build, Apple silicon).
- A new case goes into both trace programs, or the check fails.
- The Go trace program is outside `internal/cpu`, whose coverage floor counts every package below it.
- A bus must be `'static`: it owns its devices rather than borrowing them.
