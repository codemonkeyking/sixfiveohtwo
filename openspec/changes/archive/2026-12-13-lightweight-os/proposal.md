# Proposal

## Why

The machine has a hex monitor but no notion of files beyond one path per command. A small Linux-style OS gives it a working directory over a mounted host folder, a shell with familiar built-ins, and programs that live in `/bin` instead of being typed or assembled by hand.

## What Changes

- **`go65 -root dir`** mounts the host directory `dir` as `/` and boots into a shell instead of the monitor. No path can reach outside `dir`.
- **A 6502 shell in ROM** (`rom/shell.asm` at `$DA00`). It uses the free ROM after the monitor extension plus the editor's former `$E400`–`$EFFF`. It prints a `/path$ ` prompt, reads a line, and splits it into words.
- **Built-ins:**
  - `cd [dir]`
  - `mkdir dir`
  - `ls [-l] [dir]`: names, a trailing `/` on directories; `-l` adds a type and size
  - `cat file...`
  - `cat > file` and `cat file... > file`: write typed lines until Ctrl+D, or copy files
  - `mon`: enters the monitor
- **Other commands load from `/bin`.** `name` runs `/bin/name` (a binary whose first two bytes are its load address) or, if that does not exist, `/bin/name.asm` (assembled as `RUN` does). The shell JSRs the program, which returns with RTS. `name: command not found` otherwise.
- **A syscall jump table** (open, read, write, close, readdir, chdir, mkdir, getcwd, exec, screen). The shell and `/bin` programs use it, and the host performs the file system work through new request codes at `$93`.
- **OS RAM** `$1800`–`$1FFF`: a 256-byte I/O buffer, the current directory, and argument space.
- **BREAKING** The resident editor leaves ROM to make room. It becomes the `/bin` program `examples/bin/vi.asm`, which uses the syscalls to read and write files and the `screen` syscall for terminal full screen. The monitor loses `E`, so files can't be edited from the monitor for now. Host requests 7/8 (editor open/write) are removed, and 9/10 become the `screen` syscall.

## Capabilities

### New Capabilities

- `os-filesystem`: the mounted root, path rules, and the syscall interface.
- `os-shell`: boot, prompt, built-ins, redirection, and `/bin` programs.

### Modified Capabilities

- `go-host`: the `-root` flag.
- `asm-editor`: the editor is `vi` in `/bin`, started from the shell, with file I/O through the syscalls.
- `hex-monitor`: `E` and the editor's terminal full-screen requirement are removed.
- `firmware-rom`: the shell replaces the editor in ROM.

## Impact

- New `rom/shell.asm` and `include/os.asm` (syscall names), embedded in `rom/firmware.go` and loaded by `computer.New`. `rom/editor.asm` is removed from the firmware and moves to `examples/bin/vi.asm`. The monitor's `E` dispatch goes away.
- `internal/monitor` (or a new `internal/osfs` package) services the new request codes with `os.Root`.
- `cmd/go65`: `-root`, boot PC, and window/terminal start.
- Examples: `examples/` is the sample root (`go65 -root examples`), with `examples/bin/vi.asm` and `examples/bin/echo.asm`.
- `internal/monitor` editor tests and `features/asm-editor.feature` move to driving `vi` from the shell.
- Docs: ADR 0065 (amends ADR 0059's placement of the editor), memory map (`$1800`–`$1FFF`, shell ROM, no editor ROM), README (`E` removed), `docs/os.md`.
