# 85. Rename syscall with the destination in IOBUF

Date: 2026-12-19

## Status

Accepted

## Context

The OS shell ([ADR 0065](0065-lightweight-os.md)) could create and remove files but not rename or move them. Every syscall took at most one path, through `PATHPTR` at `$A0`. Zero page `$A0`–`$AF` is full apart from `$AD`, and `$AE`/`$AF` is `ARGPTR`. cc65's `rename()` calls a target function `_sysrename(oldname, newname)`.

## Decision

- `SYSRENAME` is a new jump-table slot at `$DA2D`, request 29, after `SYSREMOVE`. Earlier slots keep their addresses.
- The source path is at `PATHPTR`, as for every other syscall. The destination is a NUL-terminated string in `IOBUF` (`$0400`), the syscall data area. If no NUL ends it within 256 bytes, the call fails with `ENOENT`.
- The host (`osfs.FS.Rename`) does all the path work. A destination that is a directory gets the source's last name appended. A file at the destination is replaced, as with POSIX `rename(2)`, unless the source is a directory (`EISDIR`). The root, `/dev`, and a directory moving into itself are refused with `EACCES` before anything changes. `os.Root.Rename` keeps both ends inside the mounted root.
- The shell's `mv src dst` built-in copies `dst` into `IOBUF` and calls the slot. It takes exactly two names. `lib/go65` implements `_sysrename` the same way, so C `rename()` works.

## Consequences

- A rename overwrites `IOBUF`. Programs already treat it as scratch.
- A later syscall that needs two paths can follow the same convention.
- `mv` does not take several sources or flags, and there is no `cp`.
