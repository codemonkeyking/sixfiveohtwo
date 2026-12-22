# Design

## Context

See proposal.md for motivation. Constraints that shape the approach:

- `$FFFE` is in ROM and programs cannot write it. No image writes `$FFFA`–`$FFFF` today, and the specs keep the kernal image out of it.
- Programs use BRK as a frame stop, so `HardwareBRK` must stay off in the product.
- `RunFromMemory` calls `Pause` before each instruction, and the terminal session prints a character when `Pause` sees PC at COUT.
- The host paces only at BRK and key waits, and a BRK also takes a pending key.
- `docs/hardware.md` reserves slot `$0890` for the timer.

## Goals / Non-Goals

**Goals:** deterministic timing from the cycle counter; no cost per instruction while no IRQ is enabled; a protocol real hardware can follow.

**Non-Goals:** cycle-exact interrupt latency (the NMOS one-instruction delay after `CLI`), NMI and RESET.

## Decisions

**Registers, slot `$0890`**

| Address | Name | Use |
|---|---|---|
| `$0890` | `TMRCTL` | bit 0 run, bit 1 IRQ; a store with bit 0 restarts |
| `$0891` | `TMRSTAT` | load `$80` when expired; store acknowledges |
| `$0892`/`$0893` | `TMRPER`/`TMRPERH` | period in cycles |
| `$0894`/`$0895` | `TMRCNT`/`TMRCNTH` | tick count |
| `$0896` | `TMRHALT` | store halts until the next tick |
| `$0898`/`$0899` | `TMRVEC`/`TMRVECH` | handler address |

**Count cycles, not host time.** The timer stores its start cycle and derives ticks as `(Cycles − start) / period`. Runs repeat exactly, speed follows `-hz`, and ticks cannot drift. Wall time would make tests flaky and split the timer from WAIT.

**A nil-able IRQ line on the CPU.** `CPU.IRQ func() bool` is set only while the timer's IRQ bit is on, so other programs pay one nil check. `RunFromMemory` tests it after the resume check and before `Break` and `Pause`, then starts the loop again. Testing after `Pause` would print a character twice when an IRQ lands on COUT. An IRQ entry counts as a step, so a handler that never acknowledges still reaches the limit. BRK and IRQ share one push-and-vector helper. `ExecuteBytes` does not take IRQs.

**The vector lives in the timer.** ROM's handler ends in `JMP (TMRVEC)`. A RAM vector would need two bytes that no program, C runtime or OS buffer owns, and could go stale. A register pair resets with the timer. The handler (about 17 bytes, at `$EFA0`) and the `$FFFE` word go in `rom/monext.asm`, which keeps the kernal out of the vectors. The free-ROM pin drops by the bytes used.

**Halt as a register.** The NMOS 6502 has no `WAI`. A store to `TMRHALT` advances `Cycles` to the next tick. In hardware the FPGA drops `RDY`, as it already does for the memory manager. A set expired flag makes the halt return at once, so a slow frame does not lose a whole period.

**The host sees a halt as a run stop.** The device sets `CPU.Halted`, and `RunFromMemory` returns stop `halt` only when `RunOptions.Halts` asks for it, else it clears the field and goes on. The session pump and `runHosted` ask: they sync the clock, flush the screen, check for Ctrl+C and resume. Monitor GO and nested host calls do not. Using BRK for this instead would take a key per tick, and `sleep` would then eat typed-ahead commands.

**Host calls inside a run mask IRQs.** `screenWrite` and `randomByte` run ROM code mid-program and already save the flags; they also set I so a handler cannot run inside them.

**Lifetime.** The shell's stage-done request (its signal after every program), a host stop of a program, and the end of monitor GO reset the timer. `endProgram` alone is not enough: it also serves `SYSCLOSE $FF`, which a running program may call. `osOptions` passes a port only with a root mounted, so the reset is its own option that both session kinds pass. A run of `go65 file.asm` ends with the process.

**`sleep`** uses a 17050-cycle period and 60 halts per second, with no BRK. **`examples/ticks.asm`** updates a counter from an IRQ handler while the main loop halts.

## Risks / Trade-offs

- [A handler that calls the kernal or uses the memory manager corrupts the code it interrupted] → Document that handlers save A, X and Y, avoid `$00`–`$09`, the kernal and the memory manager, and acknowledge the tick.
- [The I flag survives a program that ended after `SEI` or inside a handler] → Programs that want IRQs run `CLI` first; the example does.
- [Ticks stop during a key wait, because cycles do] → Document it; a program that needs both polls `KEYLAT` with BRK frames.
- [WAIT runs longer with IRQs on, by the handler's cycles] → Expected on a 6502; its spec counts cycles without interrupts.
- [A period shorter than the handler starves the main program] → Same as hardware; Ctrl+C still works through slices.
