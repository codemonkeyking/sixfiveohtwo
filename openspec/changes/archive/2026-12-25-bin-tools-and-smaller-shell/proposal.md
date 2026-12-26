# Proposal

## Why

The shell has about 300 of its 5,376 bytes left (ADR 0145), so quotes, `&&` and `$?` do not fit. Seven of its eleven built-ins need nothing that only the shell has. There is also no way to find text in files, and `cat a > b` is no exact copy: it turns every `$0D` into LF.

## What Changes

- `ls`, `cat`, `more`, `rm`, `mv`, `mkdir` and `clear` become programs in `/bin`. They are used as before. This frees about 900 bytes in the shell.
- `cd`, `exit`, `sh` and `mon` stay built in.
- New programs: `cp`, `head`, `wc` and `grep`.
- The host assembles these eleven programs also in native build mode, as it does `sh` and `splash`. Built by `run`, a command loses its pipe or redirect.
- `more` pages all files it is given, as its spec says. Today it shows only the first.
- **BREAKING** A root needs these programs in its `/bin`. In a root with only `bin/sh.asm`, `ls` prints `ls: command not found`.
- **BREAKING** `ls` and the others load at `$0A00`, so what a program left there is gone when `mon` looks at it after one of them.

Not included: quotes and `&&` (backlog 8), the special parameters (11), moving the ROM routines that `ls` uses (5), and options beyond those in the specs.

## Capabilities

### New Capabilities

- `bin-tools`: the programs `cp`, `head`, `wc` and `grep`: their arguments, output and errors.

### Modified Capabilities

- `os-shell`: which commands are built in and which are programs of `/bin`, and `more` with several files.
- `native-run`: the programs that the host assembles in native mode.

## Impact

- `examples/bin/sh.asm`, eleven new `.asm` programs in `examples/bin/`, and code they share in `examples/lib/bin/`.
- `include/os.asm`: a name for the shell's line editor, which `cat` calls. No change to the ROM or the memory map.
- `crates/osfs` (what the host builds), `crates/testroot` and the tests that make roots, `crates/bundle` (these programs as images in the app).
- ADR 0151, `docs/os.md`, `docs/backlog.md`, and the deck slides `os`, `glance` and `next`.
- Comes after `macos-installer`, which adds `crates/bundle` and is not committed yet.
