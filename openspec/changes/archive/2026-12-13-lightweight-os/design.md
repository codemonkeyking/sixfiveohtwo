# Design

## Context

- **Firmware layout.** Kernal `$F800`, monitor `$F000` (full), editor `$E400`–`$EFA9`, and monitor extension `$D100`–`$D95C`. Free ROM is `$D95D`–`$E3FF`, about 2.7 KB (ADR 0064).
- **Host requests.** Firmware asks Go for host work by storing a request code at `$93` and calling YIELD `$F7F0`. `Host.pump` services it, as for `S`/`L`/`A`/`RUN` and the editor's open/write (codes 1–12).
- **Running programs.** RUN runs a program in GO slices with BRK as a frame stop. The host restores the saved CPU state around GO (`captureGo`).
- **Free RAM.** `$1700`–`$1FFF` is free, except the editor's path buffer at `$1700` while `E` runs.
- **The editor.** It is about 2.9 KB of 6502. Its gap buffer lives in aux through the `$2000`–`$9FFF` window, with zero page `$60`–`$8D`. It talks to the host through requests 7/8 (open/write) and 9/10 (full screen on/off).
- **Go version.** Go 1.27 has `os.Root`, which opens paths without leaving a directory, symlinks and `..` included.

## Goals / Non-Goals

**Goals:**
- The shell, its parsing, and its output run as 6502 code. Go only touches host files.
- One syscall table that the shell and `/bin` programs share.
- Every host path goes through `os.Root`.

**Non-Goals:**
- Pipes, `|`, `<`, environment variables, job control, permissions, users, `rm`/`mv` built-ins (these can be `/bin` programs later).
- Exposing the mount to the monitor's `S`/`L`/`A`/`RUN`/`E`, which keep host-relative paths.
- BRK frames or Ctrl+C for `/bin` programs. A program runs to RTS, as monitor `GO` does today.

## Decisions

1. **`rom/shell.asm` at `$DA00`, using the editor's former space.** The resident editor is removed from ROM, so the shell has `$DA00`–`$EFFF` (5.6 KB). It starts with the syscall jump table, then the shell, and must stay under `$F000`. It uses its own line reader (RDKEY/COUT, Backspace, Return) because the monitor's `get_line` is not callable. It uses zero page `$A0`–`$AF`, now reserved for the OS. Alternative: extend the monitor. Rejected, because the monitor segment is full.
2. **One request code per syscall.** Codes 13–22 are OPEN, READ, WRITE, CLOSE, READDIR, CHDIR, MKDIR, GETCWD, EXEC, and SCREEN. OPEN also returns the file size. Arguments go in zero page `$A0`–`$AF`: path pointer, handle, mode, count, and status. Data goes through the I/O buffer `$1800`–`$18FF`. Results are status, count, and size. The ROM stub sets carry from the status byte. This keeps each Go handler small and testable, and the 6502 interface reads like `open(2)`/`read(2)`.
3. **The `internal/osfs` package owns the mount.** A `FS` holds the `os.Root`, the cwd string, and a handle table of up to 4 files or directory iterators. Its methods take a cwd-relative or absolute path and clean it with `path.Clean` against the cwd, so `..` at `/` stays `/`. The `monitor.Host` gets `WithFS(*osfs.FS)` and forwards codes 13–22. Error codes map to Linux names: 2 ENOENT, 17 EEXIST, 20 ENOTDIR, 21 EISDIR, 9 EBADF, 24 EMFILE. The shell prints the matching messages.
4. **EXEC loads and the shell calls.** EXEC finds `bin/<name>`, else `bin/<name>.asm`. Binary images load at their 2-byte header address. `.asm` files are read through the root and assembled with `.include` resolved from the host `bin` directory (`assemble.AssembleIn`). Both go through the same firmware-range refusal as `A`/`RUN`. EXEC returns the entry address. The shell copies the typed line to `$1A00` before splitting it in place at `$0200`, sets `ARGPTR` (`$AE`/`$AF`) to the text after the command word in that copy, and JSRs through an indirect trampoline. Programs run inside the monitor-style pump in `MonSlice` slices. This matches the monitor's own long operations and needs no GO context.
5. **The cwd lives in the host.** `getcwd` copies it into `$1900`–`$19FF` for the prompt. Keeping it in Go avoids 6502 path arithmetic. The ROM only prints it.
6. **Redirection is cat-only.** The parser looks for a `>` word. `cat > f` opens `f` for writing and copies typed lines into the I/O buffer in blocks. `cat a b > f` reads blocks from each source and writes them out.
7. **Boot.** `go65 -root dir` opens the `osfs.FS`, creates the computer, and sets PC to the shell's cold entry. The window or terminal session then runs as the monitor's does (`StartWindow`/`Start` with a start-PC option). The `mon` built-in JMPs to `$F000`.
8. **The editor becomes `/bin/vi`.** `rom/editor.asm` moves to `examples/bin/vi.asm` with `* = $A000`, including `include/kernal.asm` and `include/os.asm`. It keeps its aux gap buffer, zero page `$60`–`$8D`, and status row. Changes:
   - It reads its path from `ARGPTR` instead of the monitor line buffer.
   - Open reads the file in 256-byte blocks through `read` and copies each block into the top of the aux buffer through RAMWRT. Files over 32768 bytes are refused, using the size from a `readdir`-style stat (the `open` result reports the size).
   - `:w` writes the buffer in blocks through `write`.
   - Full screen is the `screen` syscall (formerly requests 9/10).
   - `:q` returns with RTS to the shell.
   - The path buffer stays at `$1700`, outside the OS RAM at `$1800`–`$1FFF`.

   The host drops requests 7/8. The monitor's `E` dispatch is removed and `E` falls through to the address parser.
9. **`.include` in `/bin/*.asm` resolves on the host.** The root confines which program a command name finds. Assembler includes resolve relative to the source's host path, so `examples/bin/vi.asm` can include `../../include/kernal.asm`. A root's sources can therefore read host files through `.include`; that is acceptable for a local development mount and is recorded in the ADR.
10. **ADR 0065** records the OS ROM, the editor's move to `/bin/vi`, request codes 13–22, zero page `$A0`–`$AF`, OS RAM `$1800`–`$19FF`, and the `/bin` formats.

## Risks / Trade-offs

- [The shell and line reader may not fit in about 2.5 KB] → keep messages short and share the print helpers. If it overflows, move the syscall stubs to the remaining gap after the monitor extension.
- [Programs use zero page `$A0`–`$AF`, which the README listed as free] → document it as OS-owned in the include and the memory map.
- [A `/bin` program that never returns hangs the shell] → same as monitor `GO`. Ctrl+C support is a follow-up.
- [`.include` can name host files outside the root] → accepted for a development mount (decision 9).
- [Editing from the monitor goes away] → the user accepted this. `vi` runs only under `-root`.
- [`vi` at `$A000` overwrites a program the operator loaded there] → it is a normal `/bin` program. The editor tests move from protecting `$A000` to protecting main data RAM.
