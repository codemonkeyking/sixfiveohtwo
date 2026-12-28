# 187. Breakpoints, steps and names in the monitor

Date: 2026-12-27

## Status

Accepted

## Context

`G` ran a program to its end. To see what happened on the way one had to put `BRK` into it, and could not go on after that. Addresses had no names.

## Decision

- **The ROM reads the commands, the host runs the program**, as for `G` ([ADR 0033](0033-resident-hex-monitor.md)). `BP`, `S`, `N` and `G` without an address are requests 32 to 35 at `$93`. The host stops before an instruction, so nothing is written into the program. Rejected: a debugger in `/bin`, which would need a place that no program uses, and could stop only by `BRK`, which ends a frame here, or by interpreting each instruction.
- **What the monitor uses is kept for the program**: parts of the zero page, the stack, the line, the timer, and the switches for loads and stores. It is put back when the program goes on. The cursor and the color are shared, so that the texts of both follow each other.
- **Names come from the source, when `mon` loads it.** The host assembles it anyway. For C it runs the compiler once more, up to the assembly, as `-profile` does ([ADR 0176](0176-profile-and-pictures-at-ticks.md)). There is still no symbol file that could be out of date, so an image has no names.
- **`@name`** can stand wherever an address can, as `add` is both a name and a number. Request 36 gives its address, and 37 the name of an address. A listing asks 37 for each row and each address in it. So `D` makes requests now, but it needs no answer: without a host it lists as before.
- **A program that waits for a key gets one.** It used to wait until its instructions ran out.

## Consequences

- The ROM has 1,105 bytes free instead of 1,292, and the monitor extension 54 instead of 146.
- `G` alone is no error any more once a program has stopped, and `S` followed by an address runs it.
- A program that a script or a pipe feeds takes keys that were meant for the monitor, if it asks for them.
- Voices that sounded at a stop do not sound again until the program plays the next note.
