# 191. A debugger for C, `dbx`, and variables from `mcc -g`

Date: 2026-12-27

## Status

Accepted

## Context

The monitor has breakpoints, steps and names ([ADR 0187](0187-debugger-in-the-monitor.md)), at the level of instructions. `mcc -g` writes the line of the source beside the code, and the host assembler knows the line of each address ([ADR 0190](0190-coverage-of-c-and-assembly.md)). What was missing was a debugger that speaks of lines, calls and variables, as `dbx` did in Berkeley's Unix. It must work for a program that fills the memory, and an editor should be able to use the same core ([ADR 0192](0192-an-editor-debugs-a-program.md)).

## Decision

- **A crate `debug`** knows the lines, stops, steps, calls, types and values of a program. It sees the processor before each instruction, changes nothing, and does no I/O, so it is tested without a session.
- **`/bin/dbx` is a C program, and the host swaps the memory.** `dbx` reads and prints; for the rest it makes requests at `$93`, from 40 to 49. When the program runs, the host puts the 64 KB of `dbx`, its registers, switches, timer and open files aside; at a stop it changes them back. So the program has the whole machine. The banks, the RAM under the ROM and the sound stay with the program, as `dbx` uses none of them. Both share the text page, the cursor and the color.
- **The shell loads the program.** `run` goes back to the shell as it was before it started `dbx`, with the image to load already staged. So segments, arguments and the exit status are as always, and no second loader is needed.
- **The host's loop runs it**, and asks the debugger before each instruction only while a program is debugged. Frames, keys, pace and Ctrl+C are those of any program. Its timer stands still at a stop.
- **The image comes from the source at hand.** The host builds it with `mcc -g` and assembles that, so lines and bytes belong together, and no file is written.
- **Calls are followed, not read from the stack.** A call begins at `F_name`, has its frame at its first line, and ends at `E_name`. This is right for segments, pointers, recursion and interrupts, which keep their return addresses in different places. In assembly, `JSR` and the stack pointer are followed.
- **Variables are comments of `mcc -g`**, in the order of the source: `;@p`, `;@l`, `;@b` and `;@v` for a parameter, a local, a large local and a `static`, `;@g` for a global, `;@e n` where the variables from slot `n` on end, and `;@s` and `;@m` for a struct and its members. A type is read from the left: `*` a pointer, `[3]` an array, `f` a function, `{7}` struct 7, and a letter for the rest. [mini-c.md](../mini-c.md#what--g-writes) has the table.

Rejected:

- **A part of the monitor.** The ROM has 1,105 bytes left and the monitor's extension 54.
- **Commands read by the host.** They are read in the machine everywhere else.
- **A file of symbols**, which could be out of date.
- **Walking the 6502's stack**, which mixes return addresses with other bytes.

## Consequences

- The monitor's `BP`, `S` and `N` stay as they are, for code without a source.
- `rails` keeps the full 1.02 MHz with a debugger and a breakpoint that is never reached, in the window and without one. The host is busy for 8% of the time in the window and 2% without.
- `dbx` waits for the build of a large program: about 2 seconds for `rails`.
- A program that fills the text screen and `dbx` write over each other. An editor does not have that problem.
- A variable has its place before its first value, so a stop at `int n = f();` shows what was there before.
- After Ctrl+C in the middle of a statement a value may be the one before.
- `mcc` grew by 1,646 bytes, nearly all in its last segment, which now has 10,214 of 16,384. Main memory took 64 more.
- A routine in the `.asm` file of a C program is no call in `where`; its lines belong to the caller.
