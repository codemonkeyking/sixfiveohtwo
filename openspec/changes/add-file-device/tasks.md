# Tasks

## 1. Port

- [x] 1.1 Add `internal/computer/filedev.go`: register constants `$D0C0`–`$D0CF`, the `FileDev` interface, `SetFileDev`, load/store hooks wired in `bank.go`, and `IsDevice` coverage.
- [x] 1.2 Implement the commands over main memory (path, buffer, 256-byte limit, ROM/I/O stores dropped); `ENOSYS` without a device, `EINVAL` for an unknown command.
- [x] 1.3 Add `internal/monitor` adapter from `FileDev` to `osfs.FS` and attach it with the root.

## 2. Syscalls

- [x] 2.1 Replace the file stubs in `rom/shell.asm` with a shared wrapper over the port; keep the jump table, zero-page ABI, carry and errno behavior.
- [x] 2.2 Remove the file cases from `serviceOS`; keep exec, load, screen, line, stage-done and queue.
- [x] 2.3 Add the register names to `include/os.asm`.

## 3. Tests and docs

- [x] 3.1 Go tests for each command, ROM/I/O buffer drop, no-root `ENOSYS`, handle limit, `$FF` close-all, and unchanged state after a failed command.
- [x] 3.2 Godog scenario that a program using the port directly reads and writes a file, and that an existing `/bin` program is unchanged.
- [x] 3.3 Write ADR 0099, update `docs/adr/README.md` and the AGENTS.md record list, `docs/memory-map.md`, and the deck slides `memmap`, `os`, `syscalls`, `glance`, `next`; republish the deck.
- [x] 3.4 Run `make test`, `make lint`, `make bdd`.
