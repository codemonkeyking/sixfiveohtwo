# Design

## Context

- `MCFAR` in `crt.asm` loads a callee's segment and, on return, the caller's, with one memory-manager fetch each (ADR 0091). The window is `$7800`–`$B7FF`; there are six bank slots (ADR 0110).
- The ROM loader reads an extended image twice, first to check it and then to place it, and closes it (ADR 0108). It refuses segment numbers above 5.
- The loader takes the image's absolute path from `IOBUF`. The shell does not write `IOBUF` between a successful exec and the jump to the program, so the path is still there when the C runtime starts. For a source built by the host it is `/dev/image`.
- The file device moves up to 256 bytes a command into main memory, adds no cycles, and has no seek. There are four handles.
- `mcc` keeps a function's segment in 3 bits, and its cc65 build must fit below `$BB00`.

## Goals / Non-Goals

**Goals:** larger programs, and overlay programs that own banks 2 and 3, with the same image format and the same generated calls.

**Non-Goals:**
- Demand paging, and swapping data or constant tables. With seek, a program can read tables from a data file itself.
- A larger resident part, a larger window, or two windows.
- Raising the other limits of `mcc` and `asm` (210 functions, 8 KiB of strings, label space).
- File segments for hand-written assembly beyond what the image and loader give it, or for cc65 programs.
- File segments on the Go reference loader (`NativeLoad` off), which refuses them as it refuses segment 6 today.

## Decisions

**The number of a segment says where it lives.** 0–5 have a bank slot, 6–31 are in the file. The image format, `.overlay n`, `FSEG_name` and `MCFAR`'s calling sequence stay as they are, and `$FF` still means resident. `-overlay` starts at 0 and `-paged` at 6. Rejected: a flag for each segment in the image, which changes the format for no gain.

**Segments stay in the one image file, found by seek.** Rejected: a file for each segment, which `mv`, `rm` and `cp` would separate from its program and which `/dev/image` cannot serve; and reading from the start of the file each time, up to 1,700 commands for the last segment.

**Seek is command 13.** It takes the handle in `FILEHND` and a 24-bit position in `FILESIZ`, whose three bytes already keep what is stored in them. It works on files open for reading and on `/dev/image`. A directory gives `EISDIR`, a file open for writing `EBADF`, any other `/dev` stream `ESPIPE` (29). A position past the end is allowed, and a read there gives 0 bytes. The bridge of `docs/hardware.md` already keeps a position for each handle, so this adds no state.

**The runtime keeps the image open.** At startup, before anything writes `IOBUF`, it opens the path there, walks the segment records with seek, and keeps the 24-bit offset and the length of each file segment. The handle stays open until the program returns or calls `exit`. Opening once means that `cd`, or a build that renames a new image over the old one, cannot feed the program the wrong bytes. The price is one of four handles, so such a program can have three files open. Rejected: opening the path for each load, which has that fault and fails when all handles are in use.

**The code is a library file of its own.** `/lib/mcc/ovfile.asm` holds the walk, the table and the file read. `mcc` includes it only when a program has a file segment, and otherwise writes stubs, as it does for `MCFCLOSEALL`. Other programs grow by a few bytes, not by the reader.

**No cache.** A load of 16 KB is 64 commands. At an estimated 40 cycles each that is about 2,600 cycles, and only the length of the segment is read. A loop that calls across two file segments pays it twice a turn. The remedies need no new code: `-overlay` keeps the first six segments in the banks, and functions that sit together in the source share a segment. Rejected for now: a cache in free bank memory, since `-paged` exists because those banks are taken; and a second window, which halves the largest function. Task 3.4 measures the real cost, and the ADR records it.

**The loader skips file segments in both passes.** It still checks their number, length and bytes in pass 0. In pass 1 it eats them as pass 0 does, whatever their order.

**`mcc` keeps one bit, not a number.** Calls only ask whether the callee is in the current segment. A bit in `fsig`, cleared for all functions when a segment opens, answers that for any number of segments and takes no memory.

**`asm` names its segment files `prog.t00` to `prog.t31`.** Today's `prog.tm0` has room for one digit only.

**A failed read ends the program.** The caller's code is no longer in the window, so there is nothing to return to. The runtime prints a message, closes the files and leaves through the saved stack pointer with status 1.

**ADR 0130** records these decisions and amends ADR 0091 and ADR 0108.

## Risks / Trade-offs

- [The loader has little ROM to grow into] → The change is about 20 bytes. Texts of the shell next to it can move to other gaps, as in ADR 0128. Task 2.1 does this first.
- [The cc65 build of `mcc` may not fit below `$BB00`] → The one-bit scheme adds no data, and the existing build tests fail if the code is too big.
- [A program started from the monitor with `G` has no path in `IOBUF`] → The runtime checks that the file it opens is an extended image that holds its segments, and stops with the message otherwise.
- [A C program that drives the file port itself can close the handle, or all of them] → Documented. The next far call then ends with the message, unless another file has taken the handle.
- [A real SD card is far slower than the simulator] → Noted in `docs/hardware.md`; a cache can be added behind `MCFAR` later without a new image format.
