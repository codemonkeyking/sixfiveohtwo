# Design

## Context

See proposal.md. Observed today:

- File operations are `osfs.FS` methods (`OpenFile`, `Read`, `Write`, `CloseHandle`, `ReadDir`, `Chdir`, `Mkdir`, `Remove`, `Rename`, `Stat`, `Cwd`). `serviceOS` (`internal/monitor/osreq.go`) copies arguments out of zero page and `IOBUF`, calls them, and copies results back.
- The I/O page is `$D000`–`$D0FF`. In use: switches, `BANKSEL` `$D070`, memory manager `$D080`–`$D08B`, standard I/O `$D0A0`–`$D0A2`, clock `$D0B0`–`$D0B7`. `$D0C0`–`$D0CF` is free.
- Devices are wired in `internal/computer/bank.go` (`mapLoad`/`mapStore`) behind small interfaces (`StdIO`); the processor never imports the monitor or `osfs`.
- The shell's ROM region has roughly 2.7 KB of slack; each stub is a few bytes today.

## Goals / Non-Goals

**Goals:** a file port any 6502 code can drive; the existing syscalls keep their exact ABI; later PRs (native exec, images) use the port directly.

**Non-Goals:** exec, load, screen, line, stage-done and queue (they stay requests, moved by later PRs); new file features (seek, truncate, append beyond mode 2); file permissions.

## Decisions

- **Registers at `$D0C0`–`$D0CF`**: `FCMD` C0, `FERR` C1, `FHAND` C2, `FMODE` C3, `FPATH` C4/C5, `FBUF` C6/C7, `FCNT` C8/C9, `FDIR` CA, `FSIZE` CB–CD, CE–CF reserved. A store to `FCMD` runs at once, like `MMCMD`; the CPU registers and cycles are unchanged. `FCMD` reads 0.
- **Pointers, not a fixed buffer.** Path and buffer are 16-bit main-memory addresses, so the stubs point `FBUF` at `IOBUF` and a native program can read straight into its own memory. Alternative considered: byte-wise `FDATA` register like `$D0A2`; rejected as 256 loads per block and a worse fit for `BCOPY`-style bulk work.
- **Same semantics, no new ones.** Commands map 1:1 onto the `osfs.FS` methods. stat writes its 4-byte modification time to the buffer, as `SYSSTAT` does to `IOBUF`; readdir writes the NUL-terminated name there; rename reads the destination from the buffer.
- **Host side is an interface** `FileDev` in `internal/computer` (like `StdIO`), implemented over `osfs.FS` by the monitor. The port reads and writes main memory itself and drops stores to `$D000`+.
- **Stubs become wrappers.** One shared ROM routine copies `PATHPTR`, `FD`, `OMODE`, `COUNT` into the registers, stores the command, then copies `FERR`, `FCNT`, `FDIR`, `FSIZE` back to `ERRNO`, `COUNT`, `DFLAG`, `SIZE` and sets carry. Behavior is checked by running the existing shell and `/bin` features unchanged.
- **`serviceOS` loses the file cases** once the stubs use the port; exec, load, screen, line, stage-done and queue stay.
- **ADR 0099** records the register map and the decision to keep the yield path only for the non-file requests.

## Risks / Trade-offs

- The port adds I/O addresses that a program can poke while a pipe or redirect is active; the standard-I/O port already has that property, and `/dev` streams keep their rules.
- ROM size: the shared wrapper must be smaller than the eleven inline request stubs plus their callers; if not, move `ls`/`cat` helpers out.
- A buffer aimed at main memory that overlaps the OS buffers is the program's own bug; the port does not guard `$0000`–`$07FF`.
- Cycle cost is zero, unlike a real disk; consistent with `MMCMD` and the existing yield.

## Open Questions

None.
