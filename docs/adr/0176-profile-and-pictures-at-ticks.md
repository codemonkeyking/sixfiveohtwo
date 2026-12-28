# 176. A profile, and pictures at ticks

Date: 2026-12-27

## Status

Accepted

## Context

Each large example was made faster with throwaway scripts that counted the cycles of each function and took pictures in the middle of a run.

## Decision

- **`six -profile file`** prints a table when the run ends. The file is the `.asm` source of the program, or its `.c` source under `-root`, which the tools of the root compile again out of sight, up to the assembly. No symbol file is written by any tool, so nothing can be out of date without being seen: names come from the source, by the host assembler, which gives the same addresses as `asm`.
- **Routines are found, not declared**: the label at the origin, what a `JSR` names, what has its address taken (`#<name`, `.byte <name`), and what another routine jumps or branches to. Any other label belongs to the routine above it.
- **Calls are followed by the stack pointer.** A routine is entered when its first instruction runs, whether by `JSR`, by a jump or by running into it, and left when the stack is above where it was. That also covers functions called through a pointer, and an exit from the middle of the program.
- **In a session only the program with the name of the source counts**, from its origin to its return, and all its runs are added up.
- **`-ticks 60,300`** goes with `-screenshot` and writes a file for each tick. It counts from the start of the run, as `-cycles` does. If the run ends before a tick, that is an error.
- A headless run with either option and piped input is not paced, as a recording is not ([ADR 0117](0117-record-video-with-ffmpeg.md)).

## Consequences

- A session that is not profiled asks one more question for each instruction, whether there is a trace.
- A routine that takes its own return address from the stack counts as left there.
- Overlays share addresses, so their code is one row, `(elsewhere)`.
