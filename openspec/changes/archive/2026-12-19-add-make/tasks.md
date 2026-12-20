# Tasks

## 1. OS support

- [x] 1.1 `osfs.FS.Stat` and the `SYSSTAT` slot in `rom/shell.asm` and `include/os.asm`; Go tests for a newer file, a directory and `ENOENT`.
- [x] 1.2 `SYSQUEUE` and the shell loop that echoes and runs queued lines, clearing the queue on the first error; Go tests for order and for stopping.
- [x] 1.3 `lib/go65` bindings (`stat`, queue call) and a `stat` entry in `lib/mcc/stdio.h`.

- [x] 1.4 Exit status: `EXITST` at `$AD`, set by `exit(n)` in cc65 and mini-C programs and by the shell's own errors, read by the host at each prompt to drop the queue; Go tests for the drop.

## 2. make

- [x] 2.1 `examples/bin/make.c`: parse rules and comments, pattern rules, `$@` and `$<`, `-f`, errors as `file:line: message`.
- [x] 2.2 Staleness walk that queues commands depth first; "up to date" and "No rule" messages.
- [x] 2.3 `examples/Makefile` for `hello`; a BDD scenario in `features/` that builds it twice and sees the second build do nothing.

## 3. Docs and gates

- [x] 3.1 ADR 0095 and its README index entry; update `AGENTS.md` current records.
- [x] 3.2 Update deck slides `os`, `syscalls`, `examples`, `glance`, `next`; remove item 4 from `docs/backlog.md`.
- [x] 3.3 Run `make test`, `make lint` and `make bdd`.
