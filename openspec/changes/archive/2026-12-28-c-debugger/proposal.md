# Proposal

## Why

The monitor can stop and step a program, but only by instructions ([ADR 0187](../../../docs/adr/0187-debugger-in-the-monitor.md)). Somebody who writes C has to find the line, the caller and the variables in the assembly. Unix had `sdb` and `dbx` for this when the Apple //e was sold.

## What Changes

- `dbx prog.c` in the shell stops a C program at a line or a function, steps by lines, and shows who called, variables and the source. It takes `.asm` programs too, without variables.
- `mcc -g` also writes the variables, their types and their places as comments. The program stays the same.
- `six -root dir -debug :port` answers the Debug Adapter Protocol on this computer, so that Visual Studio Code can debug a program in the window: breakpoints in `.c` and `.asm` files, steps, calls, variables, registers and memory.
- A small extension in `editors/vscode/` tells the editor about it.

Lines and `where` come first, then variables, then the editor. Each part is useful without the next.

Out of scope: changing variables, expressions with arithmetic, conditional breakpoints, watchpoints, `up` and `down`, programs that exist only as images, and starting `six` from the extension.

## Capabilities

### New Capabilities

- `c-debugger`: `dbx`, and what stopping, stepping, calls and variables mean for a program with a source.
- `debug-adapter`: `six -debug` and the extension for the editor.

### Modified Capabilities

- `mini-c`: `mcc -g` writes variables and types.

## Impact

- New crates `crates/debug` (lines, calls, variables) and `crates/dap` (the protocol). No new dependency.
- `crates/assemble`, `crates/monitor`, `crates/osfs`, `crates/cc`, `crates/six`
- `examples/bin/dbx.c`, `examples/src/mcc/`, and the image of `mcc`
- ADR 0191 and 0192, `docs/mini-c.md`, `docs/os.md`, `docs/testing.md`, README, `AGENTS.md`, the deck
- No change to the memory map, the ROM or the public CPU API
