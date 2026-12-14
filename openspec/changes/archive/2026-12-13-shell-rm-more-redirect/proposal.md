# Proposal

## Why

The OS shell can make files but cannot delete them, and a long file scrolls past faster than it can be read. Redirection works only for `cat >`, so no other built-in or `/bin` program can write its output to a file, read its input from one, or feed another command.

## What Changes

- New built-in `rm file...` removes files through a new `SYSREMOVE` syscall. It refuses directories.
- New built-in `more [file...]` shows text one screen at a time and waits for a key between pages. With no file it reads standard input.
- `cmd > file` and `cmd < file` work for every command: built-ins, `/bin` programs and paths. Each operator is its own word, as `cat >` is today, and the shell strips it and its path from the arguments the program sees.
- A standard-I/O port in the I/O page (`$D0A0`–`$D0A2`), served by the host, carries the redirection. When output is redirected, CHROUT and COUT write their characters to the file instead of the screen. When input is redirected, RDKEY returns the file's bytes and then Ctrl+D at end of file. Programs need no changes.
- `cat` with no file reads standard input. `cat > file` still records typed lines until Ctrl+D, now through the general mechanism.
- `a | b` pipes commands the MS-DOS way: `a` runs to completion with its output in a host temporary file, then `b` runs with that file as its input. Only one program runs at a time, so no concurrency is needed. Chains such as `a | b | c` work, the temporary files stay outside the mounted root, and they are removed before the next prompt.

## Capabilities

### New Capabilities
- `standard-io`: the I/O-page port that redirects kernal character output and key input to host files, its hold bit, and end-of-file behavior.

### Modified Capabilities
- `os-shell`: adds `rm` and `more`, `<` and `>` for every command, and `|` pipelines; `cat` reads standard input when given no file.
- `os-filesystem`: the syscall jump table gains `SYSREMOVE`.

## Impact

- **Firmware:** `rom/shell.asm` (`rm`, `more`, redirection and pipeline parsing, the stage loop and teardown, `cat` on standard input, the `SYSREMOVE` stub), `rom/kernal.asm` (CHROUT, COUT and RDKEY check the port), and `include/os.asm` / `include/kernal.asm` (new names).
- **Go:** `internal/computer` (the port, behind a host interface), `internal/osfs` (`Remove`, redirect files, pipe temporary files), `internal/monitor` (requests 26–28 for remove, redirect and pipe stages, and wiring the port to the mounted root).
- **Tests and docs:** Go tests, `features/os-shell.feature`, ADR 0068, `docs/os.md`, `docs/memory-map.md`, the README, and the `os` and `syscalls` slides in `docs/deck`.
