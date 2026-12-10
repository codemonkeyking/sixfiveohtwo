# Design

## Context

See proposal.md. Memory is a `[65536]byte`; STA and friends assign `c.Memory[addr]` with no observers. `CYC` is a sum of opcode costs (ADR 0005), not wall time. `cmd/go65` paints with `showPage` and sleeps 50 ms on each `BRK`. Glyph `$0400`–`$0B7F`, color `$D800`–`$DF7F`, palette `$E000`–`$E03F`. The processor must not import display or stdin.

## Goals / Non-Goals

**Goals:**

- Stores from executed instructions notify a display device for mapped video RAM only.
- Clock paces wall time from `Cycles` at a settable Hz (default 1,023,000).
- `go65` TTY `.asm` runs attach both; drop launch `showPage` / `framePause`.

**Non-Goals:**

- Cycle-accurate bus timing, Apple I/O `$C0xx`, or AUX 80-column hardware.
- Changing `./examples` in this change.
- Stopping GO on `BRK` in `go65` (resume remains; delay and paint move to clock and device).

## Decisions

### 1. Write hook on the CPU, device in computer/display

Export `cpu.Store(c, addr, value)` (and use it from STA/STX/STY/RMW). Optional `OnStore func(addr uint16, value byte)` on `CPU`, nil in tests. `computer` sets the hook to the display device. Alternative: wrap all 64KiB in an interface — rejected; too many call sites and slower tests.

Direct `c.Memory[x] =` in assembler, kernal load, and tests does **not** notify. Firmware image load must not flood the terminal.

ADR 0045: public store hook; processor still does not import display.

### 2. Display device dirty flag, paint on flush

Device maps the three ranges, sets dirty, does not print per byte. Host calls `Flush` after a GO slice (and after `go65` BRK resume). `Flush` paints via existing `FormatTextPage` + `ClearTerminal` when dirty, then clears dirty.

### 3. Clock is host-only

`internal/clock` (or `computer.Clock`): `Hz`, `Start(cycles)`, `Sync(cycles)` sleeps if `cycles/Hz` is ahead of wall time. Default 1,023,000. `go65 -hz N`. Unit tests inject a fake sleeper. Processor tests stay unpaced.

### 4. go65 loop

Keep resume-on-`BRK` until `RTS`. Each iteration: `clock.Sync(c.Cycles)`, `device.Flush()`. No `showPage`, no 50 ms. Slice long GOs if needed so `Sync`/`Flush` run during CHROUT storms.

## Risks / Trade-offs

- [1 MHz hello is faster than the old 50 ms/frame] → `-hz` for slow-mo; default is machine time, not slideshow.
- [Missed STA if a handler still pokes `Memory`] → Grep opcode stores onto `Store`; tests for STA `$0400` dirty.
- [Flush every BRK still looks like a loop] → It is GO resume; paint is the device, wait is the clock.

## Migration Plan

Ship on `main`. No-arg `go65` unchanged except optional `-hz`. Rollback is revert.

## Open Questions

None. Assumed 1,023,000 Hz and `-hz`; `./examples` stays framed.
