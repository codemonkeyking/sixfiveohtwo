# Proposal

## Why

The shell makes its user type every name in full and every line again, and it cannot keep a sequence of commands. The review below ranks what a small Unix shell has and this one lacks, and [ADR 0144](../../../docs/adr/0144-second-part-of-the-shell.md) made about 2,000 bytes of room.

| Missing | Use | Cost, estimated | |
| --- | --- | --- | --- |
| Tab completion | every line | 450 bytes | built here |
| `>>` | logs, building files | 40 | built here |
| Variables | long paths, scripts | 330 | built here |
| Scripts | repeated work | 330 | built here |
| History and editing inside the line | every line | 450 | built here |
| `cp`, `head`, `wc`, `grep` | often; `cat a > b` copies | programs in `/bin`, no shell bytes | backlog |
| Quotes | names with a space | 200, in every parser of the line | backlog |
| `&&`, `$?`, `if` | scripts that decide | 150 and up | backlog |

## What Changes

- Tab completes command names and paths at the prompt, and shows the choices when it cannot go on. In lines typed to `cat` it still inserts spaces.
- `>> file` appends.
- `NAME=value` sets a variable, and `$NAME` in a line stands for it.
- `sh file` runs the lines of a file, with `#` comments.
- Up and Down recall earlier lines; Left, Right, Home and End move in the line, and typing and Backspace work there.
- The window and the terminal send Home and End as `$01` and `$05`, also for Ctrl+A and Ctrl+E.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: completion, `>>`, variables, scripts, history and editing.
- `text-window`: Home and End.
- `aux-banks`: what the shell owns in the text bank.

## Impact

`examples/bin/sh.asm`, the append flag of the stage request in `crates/monitor` and `crates/osfs`, the keys in `crates/window` and `crates/monitor`, `docs/os.md`, `docs/memory-map.md`, README, the slides `os`, `glance` and `next`, ADR 0145.
