# Design

## Context

`rm` is a built-in in `rom/shell.asm` (`b_rm`). For each name it points `PATHPTR` at the word with `setpath`, calls `sys_remove` (the `JMP` at `$DA2A`), and prints failures with `fail`. `sys_remove` stores request 26 at `$93` and yields. `internal/monitor/osreq.go` then calls `osfs.FS.Remove`, which works through `os.Root`, so a path cannot get out of the mounted root. Request numbers 13–28 are taken (25 is `ReqBank`). The jump table ends at `$DA2C`, and the free ROM space after it is large. Today every syscall takes at most one path.

## Goals / Non-Goals

**Goals:** one syscall that both renames and moves; a thin shell built-in, like `rm`; C `rename()` working for free.

**Non-Goals:** `mv a b c dir/` with many sources, `-i`/`-f`/`-n` flags, moves across devices (there is only one root), and a `cp` command.

## Decisions

- **The second path goes in `IOBUF`, not zero page.** `$A0`–`$AF` is full apart from `$AD`. `IOBUF` is already the syscall data area. The shell copies word 2 into `$0400` and the host reads a C string there. Alternative: a new `PATHPTR2` at `$AD`/`$AE`. That would collide with `ARGPTR` and take one of the last zero-page bytes.
- **Append the slot at `$DA2D` with request 29.** Earlier entries stay at their addresses, so `/bin` programs and `go65.h` users keep working.
- **The host decides "move into a directory".** `FS.Rename` resolves both paths, refuses `/dev` and `/dev/*` with `EACCES`, stats the source (`ENOENT`), and if the destination is a directory, appends `path.Base(src)`. A directory source over an existing file fails with `EISDIR`. When the destination resolves inside the source, it fails with `EACCES` before any change, so no host-specific error leaks out. Then it calls `os.Root.Rename`, which keeps both ends inside the root. Keeping this logic in Go keeps the 6502 built-in tiny, gives programs and C the same behavior, and can be unit tested.
- **Replace an existing file without asking.** This matches POSIX `rename(2)` and cc65's `rename()`. The shell has no confirmation prompts anywhere else.
- **The shell checks operand counts.** `WORDN < 3` prints `m_miss`. `WORDN > 3` prints a new `m_many` ("too many operands"). On failure the shell reuses `fail`, which prints the source at `PATHPTR`.
- **ADR 0085** records the two-path convention and the new slot. The pending mini-C change renumbers its ADR to 0086.

## Risks / Trade-offs

- `IOBUF` is overwritten by the call. → Document in `include/os.asm` that `rename` reads its destination from `IOBUF`. Callers already treat `IOBUF` as scratch.
- A destination longer than 255 bytes would run past `IOBUF`. → The host reads at most 256 bytes and fails with `ENOENT` on an unterminated string. Shell words are shorter than `LINE` anyway.
- `os.Root.Rename` needs Go ≥ 1.25. → The toolchain is 1.27.5.
