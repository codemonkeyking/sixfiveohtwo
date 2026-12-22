# 113. An interval timer and the maskable IRQ

Date: 2026-12-22

## Status

Accepted

## Context

A program could wait only by burning cycles ([ADR 0072](0072-kernal-wait.md)) or by drawing BRK frames, and could not count time while it did other work. [ADR 0079](0079-opt-in-hardware-brk.md) left IRQ and NMI unmodeled, and nothing could raise one. BRK has to stay a one-byte stop, because programs use it as a frame stop.

## Decision

- **IRQ.** `CPU.IRQ func() bool` is the IRQ line, nil when nothing can interrupt. `RunFromMemory` samples it between instructions, before `Break` and `Pause`, and with I clear runs the 6502 sequence through `$FFFE` (7 cycles, B clear). It counts as a step, so a handler that never acknowledges still reaches the limit. `ExecuteBytes` takes no IRQ.
- **Timer at `$0890`–`$089F`**, the slot [hardware.md](../hardware.md) reserved: `TMRCTL` (bit 0 run, bit 1 IRQ), `TMRSTAT` (`$80` when expired; a store acknowledges), `TMRPER` (period in cycles, 0 = 65536), `TMRCNT` (ticks), `TMRHALT` and `TMRVEC`. It counts processor cycles, not host time, so runs repeat exactly and follow `-hz`.
- **Halt.** A store to `TMRHALT` advances the cycle total to the next tick, or not at all when a tick is unacknowledged. It sets `CPU.Halted`; with `RunOptions.Halts` the run stops with `halt`, and the shell session and `go65 file.asm` pace the clock and repaint there without taking a key.
- **ROM handler.** `$FFFE` points at `$EFA0`, which jumps through `TMRVEC`, or with its high byte 0 acknowledges the timer and returns. Programs cannot write `$FFFE`.
- **Lifetime.** The timer resets after every shell program, when the host stops one, and after a monitor GO. Host calls into ROM mid-program set I.

## Consequences

- IRQ is now modeled, which ends that part of ADR 0079. NMI is still not.
- Programs that want interrupts run `CLI`. A handler saves what it changes, acknowledges the tick, and must not call the kernal, use `$00`–`$09` or use the memory manager.
- Ticks stop while the machine waits for a key, because cycles do.
- WAIT takes longer with IRQs on, by the handler's cycles.
- 17 bytes of ROM are used (4,095 free).
- A program that calls `SYSCLOSE $FF` keeps its timer.
