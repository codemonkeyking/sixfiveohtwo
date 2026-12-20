# Proposal

## Why

Building a C program inside the machine takes two commands, `cpp x.c > x.i` and `mcc x.i`, and the operator retypes both after every edit. A `make` that reruns only what changed makes the toolchain usable without the host.

## What Changes

- Add `make [-f file] [target]`, a mini-C program in `/bin`, that reads a `Makefile` of `target: prerequisites` rules with command lines, and queues the commands of every stale rule.
- Add a `SYSSTAT` syscall that returns a file's modification time, so `make` can compare targets with prerequisites.
- Add a command queue to the shell: `make` cannot run children itself because `exec` loads over the caller, so it hands command lines to the shell, which runs them in order after `make` returns and stops at the first failure.
- Ship `examples/Makefile` with a `.c` to `.i` to `.asm` pattern rule for `hello`.

## Capabilities

### New Capabilities
- `make`: Makefile syntax, staleness rules and the queued commands.

### Modified Capabilities
- `os-filesystem`: `SYSSTAT` returns a modification time.
- `os-shell`: the shell runs queued command lines and stops on the first error.

## Impact

`rom/shell.asm` (queue, stat slot), `internal/osfs` (stat), `include/os.asm`, `lib/go65` (`stat` binding), `examples/bin/make.c`, `examples/Makefile`, ADR 0095, deck slides `os`, `syscalls`, `examples`, `glance`, `next`. Removes backlog item 4.
