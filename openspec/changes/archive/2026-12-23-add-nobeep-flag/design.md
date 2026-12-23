# Design

## Context

`startLaunch` in `cmd/go65/main.go` calls `powerOn(machine, snd)` in two places: the window session and the session without a window. `powerOn` runs the ROM's beep through `Computer.Beep`, which restores the registers and the cycle count, and then rebases the sound renderer to that count. File runs return before either call.

## Goals / Non-Goals

**Goals:** leave out the beep at launch, in the host only.

**Non-Goals:** muting programs, changing the beep or its ROM routine, and a setting the 6502 can read.

## Decisions

**Name it `-nobeep`.** It says exactly what is left out. Rejected: `-quiet`, which reads as "no sound at all" or "less output", while programs still play and print.

**No environment variable.** `GO65_NO_WINDOW` exists because a machine without a display needs it for every run, including tests that never see the command line. The beep is a choice for one run, and headless runs open no audio, so nothing is heard there. A variable can be added later without breaking the flag.

**Skip the whole of `powerOn`.** The `launch` struct gets a `noBeep` field, and both calls depend on it. The rebase exists only because the beep moves the cycle count and puts it back, so without the beep there is nothing to rebase.

**Accept the flag with `.asm` files.** A file run is already silent, so scripts can pass the flag always. Rejected: an error, as for `-cycles` without a program, because here the user gets what they asked for.

**No ADR.** The default of ADR 0114 stands, and the flag is easy to reverse.

## Risks / Trade-offs

- [One boot path is missed] → Tests cover the monitor, the shell and a window session.
