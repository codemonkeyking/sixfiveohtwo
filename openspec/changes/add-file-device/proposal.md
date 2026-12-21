# Proposal

## Why

Files reach programs only through the shell ROM's syscall stubs, which store a request code at `$93` and yield to Go (`serviceOS`). That ties every file operation to the shell, to fixed zero-page arguments, and to the yield mechanism, so the monitor and the native exec and overlay work (inventory PRs 2 and 6) cannot use files directly. The standard-I/O port (ADR 0068) and the memory manager (`$D080`) show the alternative: a register port that acts at once.

## What Changes

- Add a **file device** on the I/O page: registers for a command, the path, the buffer, the byte count, the handle and the mode, and results (status, errno, size, directory flag, modification time).
- A store to the command register runs one file operation on the mounted root: open, read, write, close, close-all, readdir, chdir, mkdir, getcwd, remove, rename, stat.
- Re-implement the shell's file syscall stubs (`SYSOPEN` … `SYSSTAT`) as thin wrappers over the port, with the same zero-page ABI, `IOBUF`, errno values and 256-byte blocks. Existing programs run unchanged.
- Exec, load, screen, line, stage-done and queue requests stay on the yield path; later PRs move them.
- Without a mounted root every command fails with `ENOSYS`, as the syscalls do.
- Add an ADR and update the memory map, `include/os.asm` and the status deck.

## Capabilities

### New Capabilities
- `file-device`: the I/O-page file port, its registers, commands and error results.

### Modified Capabilities
- `os-filesystem`: the syscall jump table's file calls are served through the file device.

## Impact

`internal/computer` (new port, wired like `stdio.go`/`mm.go`), `internal/osfs` (already has the operations), `internal/monitor/osreq.go` (file cases move out of `serviceOS`), `rom/shell.asm`, `include/os.asm`, `docs/memory-map.md`, `docs/deck/` slides `memmap`, `os`, `syscalls`, `glance`, a new ADR 0099 and the ADR index.
