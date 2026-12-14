# 65. A Linux-style OS shell in ROM over a mounted host directory

Date: 2026-12-13

## Status

Accepted

Amended by the run-by-path change: `/bin` and path programs now draw BRK frames, and Ctrl+C or an unknown opcode returns to the shell prompt (`docs/os.md`).

OS RAM moved to `$0400`–`$07FF` (IOBUF `$0400`, CWDBUF `$0500`, ARGBUF `$0600`) and programs to `$0800` in [ADR 0067](0067-aux-video-banks.md).

## Context

The monitor works on host files by absolute path (`S`, `L`, `A`, `RUN`) and had no notion of a directory, a current location, or commands that live in files. We want a small Linux-style system: a shell with `cd`, `mkdir`, `ls`, and `cat`, other commands loaded from `/bin`, and every file inside one mounted host directory. The free ROM after the monitor extension (`$D95D`–`$E3FF`, about 2.7 KB) was too small for a shell and its line reader, while the resident editor filled `$E400`–`$EFA9`.

## Decision

- `go65 -root dir` mounts `dir` as `/` and boots the shell instead of the monitor. `-root` with `.asm` files is an error. The host opens the root with Go's `os.Root` (`internal/osfs`), so no path, `..`, or symlink reaches outside it. The current directory lives in the host.
- The shell is 6502 code in ROM at `$DA00`–`$EFFF` (`rom/shell.asm`). It starts with a syscall jump table: open, read, write, close, readdir, chdir, mkdir, getcwd, exec, and screen at `$DA00`–`$DA1B`, then the cold entry at `$DA1E`. Each stub stores a request code 13–22 at `$93` and calls the yield RTS at `$F7F0`. Arguments and results use zero page `$A0`–`$AF`. Data moves 256 bytes at a time through `IOBUF` `$1800`, the current directory comes back in `$1900`, and the shell keeps a copy of the typed line at `$1A00`. `$1800`–`$1FFF` belongs to the OS. Errors are Linux-style numbers (`ENOENT` 2, `EEXIST` 17, `ENOTDIR` 20, …) and the shell prints Linux-style messages.
- Built-ins are `cd`, `mkdir`, `ls [-l]`, `cat` with `> file` redirection (typed lines until Ctrl+D, or copies), `mon` (enter the monitor), and `exit`. Any other word runs `/bin/<name>`: a binary whose first two bytes are its load address, else `/bin/<name>.asm` assembled at its origin with `.include` resolved from the host `bin` directory. Both refuse to write `$D000`–`$FFFF`. The shell JSRs the entry with `ARGPTR` (`$AE`/`$AF`) at the rest of the line; the program returns with RTS.
- The resident editor leaves ROM. It becomes the `/bin` program `examples/bin/vi.asm` at `$A000`, opened as `vi path`. It reads and writes through the syscalls and uses the `screen` syscall for terminal full screen. The monitor loses `E`, and host requests 7 and 8 are removed; requests 9 and 10 stay as the full-screen enter and leave the `screen` syscall reuses.
- `include/os.asm` names the syscalls, zero page, buffers, and error codes for programs.

## Consequences

- The shell has about 5.6 KB of ROM; it uses about 1.4 KB, so there is room to grow.
- Editing files needs `go65 -root`. A monitor session has no editor until a later change mounts a root for it.
- Zero page `$A0`–`$AF` and RAM `$1800`–`$1FFF` are no longer free for programs that use the OS.
- A `/bin` program runs until RTS. BRK frames and Ctrl+C are not supported for it, and one that never returns hangs the shell.
- `.include` in a `/bin/*.asm` source can name host files outside the root. That is accepted for a local development mount.
- Programs written for the editor's old requests 7 and 8 must use the syscalls.
