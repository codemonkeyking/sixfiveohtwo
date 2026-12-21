# 99. A file device on the I/O page

Date: 2026-12-21

## Status

Accepted

## Context

Files reached programs only through the shell ROM's syscall stubs, which stored a request code at `$93` and yielded to Go; `serviceOS` then copied arguments out of zero page and `IOBUF` and called `osfs`. That tied every file operation to the shell and to the yield, so the monitor and the planned native exec and overlay work could not use files directly. The standard-I/O port ([ADR 0068](0068-standard-io-redirection-and-pipes.md)) and the memory manager show the alternative: a register port that acts at once. This is PR 1 of the plan in `openspec/changes/inventory-go-host-services`.

## Decision

- **A file port at `$D0C0`–`$D0CF`**: `FILECMD` `$D0C0`, `FILEERR` `$D0C1`, `FILEHND` `$D0C2`, `FILEMOD` `$D0C3`, `FILEPTH` `$D0C4`/5, `FILEBUF` `$D0C6`/7, `FILECNT` `$D0C8`/9, `FILEDIR` `$D0CA`, `FILESIZ` `$D0CB`–D, with `$D0CE`–F reserved. A store to `FILECMD` runs the command before the next instruction, adds no cycles and leaves the CPU registers alone. `FILECMD` reads 0.
- **Commands** 1–12: open, read, write, close, close-all, readdir, chdir, mkdir, getcwd, remove, rename, stat. Each maps onto one `osfs.FS` method with the same errno values, 256-byte blocks, four handles and `/dev` streams. An unknown command gives `EINVAL`; with no mounted root every command gives `ENOSYS`.
- **Pointers into main memory.** The path is a NUL-terminated string at `FILEPTH`; data, names, the working directory, rename's destination and stat's 4-byte time use `FILEBUF`. Bytes aimed at `$D000` and above are dropped as a store is.
- **The host side is an interface**, `computer.FileDev`, wired by `monitor.WithPort` like `StdIO`; `internal/monitor/filedev.go` adapts `osfs.FS`.
- **The syscall stubs keep their ABI.** `open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `remove`, `rename` and `stat` copy their zero-page arguments to the port and the results back (`DFLAG` and `SIZE` only after a successful open, stat or readdir that returned a name). Close with `FD` `$FF` still yields to the host, because it also ends the program and its pipe. Exec, load, screen, line, stage-done and queue stay requests; later changes move them.
- `serviceOS` loses its file cases, and a program that stored request codes 13–20, 26, 29 or 30 itself no longer works: use the jump table.

## Consequences

- Any 6502 code can read and write files without the shell ROM; the native exec build and the image and overlay work can use the port.
- The file calls need a machine wired with `WithPort`; a bare CPU with the ROM image has no I/O page to serve them.
- The register addresses may move if the hardware design in the backlog changes the I/O page.
- `docs/memory-map.md`, `include/os.asm` and the deck name the port.
