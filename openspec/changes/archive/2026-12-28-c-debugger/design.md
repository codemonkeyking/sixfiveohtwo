# Design

## Context

- The host runs programs and sees the processor before each instruction. `Host::run` in `crates/monitor` gives a shell program its frames, keys and pace. The monitor's `G` has a smaller loop of its own (`debug.rs`), in which `BRK` ends the program.
- `six_assemble::listing` gives the file and line of each instruction, by segment, from the `;@12 name.c` marks of `mcc -g`. Marks stand at statements, declarations among them, and at the start and end of a function.
- A C frame is locals, saved `MCFP`, arguments, upward from `MCFP`; `FS_name` is the size of the small locals. Every function starts at `F_name` and leaves through `E_name`. Far calls move their return address to page `$0300` (`docs/mini-c.md`, "Overlays").
- The ROM has 1,105 bytes free and the monitor extension 54. That is too little for `dbx`.

## Goals / Non-Goals

**Goals:** one core for both front ends that is tested without a session; nothing written into the program; no file of symbols.

**Non-Goals:** a debugger that would work on the paper hardware alone; replacing the monitor's `BP`, `S` and `N`, which stay as they are.

## Decisions

### Two crates: `debug` and `dap`

`debug` has the lines, stops, steps, calls, types and values. It depends on `assemble` and `cpu`, and does no I/O. `dap` has the messages and depends on `debug`. `monitor` drives a program with `debug`; `six` connects the port. So the first task needs only a source, a `Cpu` and `debug`.

### `dbx` is a C program, and the host swaps the memory

`/bin/dbx` reads lines, parses commands, and prints. For the rest it makes requests at `$93`, from 40 on, through a small `.asm` file ([ADR 0177](../../../docs/adr/0177-assembly-and-interrupts-in-c-programs.md)): load, set, list and delete a stop, run, go on (cont, step, next), a call of `where`, a value, and a line of the source for `list`. Text goes both ways in `IOBUF`.

At `run` the host puts the 64 KB of `dbx`, its registers, switches and open files aside, and goes back to the shell as it was before it started `dbx`, with the image staged, so that the shell's own loader loads the program; at a stop it changes them back. The banks, the RAM under the ROM and the sound stay with the program, as `dbx` uses none of them. The text page, cursor and color are shared, as in the monitor (ADR 0187), so the texts of both follow each other.

This answers the open question of the backlog. ADR 0187 rejected a debugger in `/bin` because it needs a place that no program uses; with the swap it needs none. Rejected: a part of the monitor (no room in the ROM), and commands read by the host (they are read in the machine everywhere else).

### The program runs in the loop of the shell

`Host::run` asks an optional debugger before each instruction and ends the slice when it wants to stop. So `BRK` frames, halts, keys, pacing, sound and Ctrl+C work as without a debugger, and `dbx` and the editor share it. Without a debugger nothing is asked. `RTS` to the start address ends the program, as `exit` also returns that way.

### The image comes from the debugged source

The host builds the program with `mcc -g`, assembles that and stages this image, so that lines and bytes always belong together. An `.img` beside the source is not used.

### Calls are followed, not read from the stack

`debug` notes a call when `F_name` is reached, with the line before it, and its `MCFP` once the frame is made. The call ends at `E_name`. This is exact for segments, pointers, recursion and interrupts, whose return addresses are in three different places. It works because the debugger is there from the start of a program. In `.asm` files, `JSR` and the stack pointer are followed instead. Rejected: walking the 6502 stack, which mixes return addresses with other bytes.

### Lines

- The assembler also tells which instruction is the first behind a mark. A stop at a line is at the lowest such address of the line in each function, so a loop's jump back does not count.
- `stop in` is the first mark after that of the function itself, when the frame exists.
- `step` ends at the first instruction behind a mark with another line or call, or at the same line reached again. Code without a mark, such as the library, never ends a step. `next` also needs the depth of calls to be no greater than before.

### Variables as comments

Comments that start with `;@` and a letter are ignored by today's reader of marks, and by `asm`:

| Comment | What |
|---|---|
| `;@p slot name type n`, `;@l slot name type n`, `;@b slot name type n` | A parameter, local, or large local, and its place |
| `;@v slot name type n`, `;@g 0 name type 0` | A `static`, and a global |
| `;@e n` | The end of a block: the variables from slot `n` on are gone |
| `;@s number tag bytes`, `;@m 0 name type offset` | A struct or union, and its members |

A type is written as a short text: `i`, `u`, `c`, `*c`, `[10]i`, `{17}` for struct 17. A struct is written when it is complete, and a pointer to it by number, so a list that points to itself is no problem. Block types reuse numbers, so the reader takes the last one before the place at hand. `enum` values are shown as numbers.

At the first instruction of a statement all variables are in memory, as `mcc` keeps none in registers. After Ctrl+C in the middle of one a value may be the one before.

### The protocol

- **JSON** is a module of `dap` of some 200 lines: the messages are small, and the project adds a dependency only when the standard library cannot do the job.
- **One thread reads the socket** into a channel. At a stop the host waits on the channel and on the window in turn. While the program runs, it looks at the channel at each slice.
- **Launch types a command.** The request builds the program, and the host types its path and arguments into the shell once `configurationDone` has come. So redirects, `$?` and the prompt behave as always.
- **Only this computer.** The listener is bound to `127.0.0.1`. A page in a browser can still send bytes there, so the first line has to be `Content-Length:`, and anything else closes the connection.
- **The extension** has a `package.json` and one JavaScript file that gives the editor the port. The program's window belongs to `six`, so the extension starts nothing.

## Risks / Trade-offs

- [`mcc` has little room: its last segment has about 11 KB left, but main memory ends below the window] → Put the new code in one function of the last segment; measure as the first step of that group.
- [The image of `mcc` changes] → `make tools` must give the same bytes when it builds itself, as now.
- [Asking before each instruction costs time] → Only while a program is debugged. Look an address up in a table of 64K per segment, as coverage does; measure `rails` in the window at full pace.
- [A full-screen text program shares the page with `dbx`] → As in the monitor. The editor does not have the problem, and the documentation says so.
- [`dbx` waits some seconds for a large program to be built] → It says what it does; the C tools run on the host at full speed.
- [A user's function in an `.asm` file of a C program has no `E_name`] → It is no call in `where`; its lines belong to the caller.

## Migration Plan

Nothing to migrate. The three parts (lines and calls, variables, editor) can be merged one after the other.
