# Design

## Context

`SYSEXEC` sends the command word to the host. `osfs.Exec` treats it as a name: it refuses any name with `/` as ENOENT, then tries `/bin/<name>` as a binary and `/bin/<name>.asm` as source. The shell prints `<name>: command not found` for ENOENT and `<name>: <IOBUF text>` for other errors. `.include` in `/bin/*.asm` resolves from the host `bin` directory.

## Goals / Non-Goals

**Goals:**
- Run `.asm` and binary files by path, the Linux way.
- Reuse the `/bin` loading, argument passing, and firmware refusal.

**Non-Goals:**
- A `PATH` variable, running files from the current directory by bare name, or execute permissions.
- Choosing the format by file contents (for example a `.bin` that is really source). The extension decides.

## Decisions

1. **The host decides the format.** `osfs.Exec` takes the word as a path when it contains `/`. It resolves the path like the other calls, returns ENOENT for a missing file and EISDIR for a directory, assembles `.asm` with `.include` resolved from the file's host directory, and loads anything else as a binary. This keeps the format rules in one place for `/bin` and paths. The extension rule also applies to a `/bin` file named in full: `hi.asm` finds `/bin/hi.asm` and assembles it, where before it loaded the source text as a binary.
2. **The host words path errors.** For a path the host puts `No such file or directory` or `Is a directory` in `IOBUF`. For a bare name it leaves `IOBUF` empty on ENOENT. On ENOENT the shell prints `command not found` only when `IOBUF` is empty, and otherwise prints `<word>: <IOBUF>` as it does for other EXEC errors. That is one extra test in ROM instead of a second error table.
3. **The window title** uses the file name without its extension, as for `RUN` (`./hi.asm` shows `hi`).
4. **BRK frames and stops, as under RUN.** The host marks a program as running when EXEC succeeds and clears the mark when the prompt closes every handle. While it runs, a BRK paints the page, syncs the clock, and latches a pending key, then the pump continues after the BRK. Ctrl+C, an unknown opcode, or any other stop puts `<name>: <reason>` in `IOBUF` and resumes the CPU at a new shell entry `$DA21`, which resets the stack, settles the screen, prints the reason, and prompts. The session stays open. The prompt clears `KEYLAT`, so the key that ended a program is not read as input.
5. **`S` and `L` share the binary format.** `S` writes the start address in front of the range. The ROM's `L` now just hands its arguments to the host, which reads `[addr] path`: a leading hex word followed by a path is an address override, otherwise everything is the path. The host prints the load address. This makes the ROM code shorter, and the image round-trips through `S`, `L`, `mon`, and the shell. ADR 0066 records the format change.
6. **No other ADR.** This extends ADR 0065's `/bin` rule and lifts its BRK limit without changing the memory model or runtime; the shell entry `$DA21` is appended after the existing table. ADR 0065 gets a status note. `docs/os.md` records it.

## Risks / Trade-offs

- [A program that loops without BRK or a key wait cannot be stopped in a terminal session] → Ctrl+C is checked between slices only when the host has interrupt hooks (the window and go65 terminal sessions do).
- [A program's palette changes stay after it returns] → RUN restores the palette, but the host does not see a shell program's RTS. Left as is.
- [`.include` can still reach host files outside the root] → same accepted leak as `/bin` sources.
