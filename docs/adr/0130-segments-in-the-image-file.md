# 130. Program segments that stay in the image file

Date: 2026-12-23

## Status

Accepted

Amends [ADR 0091](0091-mini-c-overlays.md) and [ADR 0108](0108-image-loader-in-6502.md).

## Context

An overlay program keeps every segment in aux banks 2 and 3 ([ADR 0091](0091-mini-c-overlays.md), [ADR 0110](0110-shell-in-bin.md)). That is six segments at most, and none for a program that draws in hires, whose pages are those banks. The segments are in the image on disk as well, and the file device ([ADR 0099](0099-file-device.md)) can read them into main memory, but it could only read a file from its start. Demand paging is not possible: a 6502 has no page fault, so code can be swapped only at a call.

## Decision

- **The number of a segment says where it waits.** 0 to 5 have a bank slot, 6 to 31 stay in the file. The image format, `.overlay n` and the calling sequence of `MCFAR` are unchanged. The loader checks the segments in the file and stores none of their bytes.
- **`mcc -overlay` starts at 0 and goes on in the file; `mcc -paged` starts at 6** and leaves the banks to the program. `cc` has both options.
- **Seek is command 13 of the file device.** It sets the position of the next read from a handle to the 24 bits in `FILESIZ`. It works on files open for reading and on `/dev/image`, and accepts a position past the end. Rejected: a file for each segment, which `mv`, `cp` and `rm` would part from its program and `/dev/image` cannot serve; and reading from the start each time.
- **The program keeps its image open.** At startup it opens the path the loader left in `IOBUF`, checks that the image ends its main bytes where the program does, and keeps the position and length of each segment. An open file is safe from `cd` and from a build that renames a new image over the old one. It costs one of the four handles.
- **The code is in `/lib/mcc/ovfile.asm`,** which `mcc` includes only in a program with a segment in the file. Others get `ovnone.asm`, a single `RTS`.
- **A failed read ends the program** with a message and status 1, since the caller's code is no longer in the window.
- **No cache.** `-overlay` already keeps the first six segments in the banks, and `-paged` exists for programs that have no bank to spare.

## Consequences

- Measured by the tests in `internal/cc/paged_test.go`: loading a segment of about 16 KB from the file takes about 2,600 cycles more than from a bank, where the copy adds none. The self-compiled `mcc` compiles `hello.c` in 8.4 million cycles with `-overlay` and 16.6 million with `-paged`. On hardware an SD card would be much slower ([hardware.md](../hardware.md)).
- The library, strings and file-scope data still have to end below `$7800`. Constant tables are not swapped; a program can seek in a data file of its own.
- `mcc` marks which functions are in the segment it is writing with one bit, where it kept a segment number in three. Its cc65 build is full: the first version of this change was 190 bytes too large to load.
- The loader has 2 bytes left before the shell's texts at `$DF8E`. `SYSEXEC` and `SYSLOAD` now share their code to make the room.
- A program that closes every handle through the file port, or starts from the monitor after `IOBUF` has changed, stops with the message.
- The Go reference loader (`NativeLoad` off) still refuses segments above 5.
