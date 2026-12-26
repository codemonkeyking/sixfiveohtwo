# Proposal

## Why

A program leaves an exit status, but nobody can see it: the shell uses it to drop queued lines and clears it. A script cannot take arguments either. `sh` has short names for both, and `&&` (backlog 8) needs the kept status first.

## What Changes

These are replaced in a line where `$NAME` is, and mean what they mean in `sh`:

- `$?`: the exit status of the last command.
- `$0`, `$1` to `$9`, `$#`, `$*` and `$@`: the name of the script, its arguments, how many there are, and all of them. `sh file a b` takes arguments.
- `$_`: the last word of the previous command.
- `$!`: always empty, as there are no background jobs.

Also:

- A command that is not found has status 127, one that cannot be loaded 126, a program stopped by Ctrl+C 130, and one that crashes 132. Other errors of the shell stay 1.
- `sh` without a file, `mon` with a bad path and a script that cannot go on set a status. Today they print an error and leave 0.
- Ctrl+C and a crash drop the queued lines. From reading the code, today the rest of the queue runs after the next command.
- **BREAKING** `$1`, `$?` and the others were left in a line as typed. `sh a b` was `too many operands`.

Not included: `$$` (no processes; it stays as typed), `$-`, `${NAME}`, `shift`, `exit n`, quotes and `&&` (backlog 8).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: the special parameters, the arguments of `sh`, the status of each way a command can end, and the queue after a stopped program.

## Impact

- `examples/bin/sh.asm`; `crates/monitor/src/lib.rs`, which sets the status of a stopped program.
- Bank 1 `$EB00`–`$EFFF`, free until now, belongs to the shell: `docs/memory-map.md`, `docs/hardware.md`, `docs/review/memory.md` and the slides `memmap` and `hwmap` where they list bank 1.
- ADR 0152, `docs/os.md`, `README.md`, `docs/backlog.md`, and the slides `os`, `glance` and `next`.
