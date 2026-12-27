# 71. Compile C with a pinned cc65 build and a go65 target

Date: 2026-12-14

## Status

Superseded by [ADR 0159](0159-no-more-cc65.md)

## Context

Every program for the simulator was 6502 assembly. We want to write programs in C against the same memory map, kernal, and OS syscalls. cc65 is the standard 6502 C compiler. It is a C toolchain on the host, not a Go module, and neither mise nor every package manager offers the same version. AGENTS.md asks for an ADR when the project takes on a dependency.

## Decision

- **cc65 is built from source at a pinned tag.** `make cc65` clones `CC65_VERSION` (V2.19) and installs it into the git-ignored `tools/cc65/`, with a stamp so a second run does nothing. CI caches that directory by version. We chose this over brew/apt and over an optional `cl65` on `PATH`, so every machine compiles with the same version.
- **A `go65` target in `lib/go65/`.** `make clib` builds `go65.lib` from cc65's `none.lib` with our modules added on top, and installs it beside `go65.cfg` and `include/go65.h` in `tools/cc65/go65/`. cc65's own code supplies the C library (string, stdlib, malloc, printf, stdio). We write only:
  - startup;
  - argv from the shell's line;
  - `open`/`read`/`write`/`close`/`remove` over the OS syscalls;
  - conio over the kernal;
  - wrappers for every kernal entry and the memory manager.
- **Memory.** Images carry the two-byte load address (ADR 0066) and load at `$0800`. Code, data, BSS, and heap stay in `$0800`–`$CFFF`, and the C stack grows down from `$CFFF`. **Zero page `$C0`–`$FF` is reserved for cc65's runtime.** Nothing in the kernal, monitor, shell, or syscalls uses it.
- **The shell compiles C.** A `.c` path, or `/bin/<name>.c` after `/bin/<name>` and `/bin/<name>.asm`, goes through `osfs.FS.Compile`. `cmd/go65` sets it to `internal/cc`, which runs cc65, ca65, and ld65 with `os/exec` in a temporary directory, then loads the image as a binary. The toolchain directory comes from `-cc65 dir`, then `$GO65_CC65`, then `tools/cc65`.
- **Errors.** `errno` uses cc65's constants, so `errno == ENOENT` and `strerror` work. `_oserror` keeps the OS's Linux-style code.

## Consequences

- The first `make test` or `make bdd` builds cc65 (about half a minute). Building it needs a host C compiler and make.
- Running a `.c` program compiles it every time. A binary in `/bin` still takes precedence.
- C programs are larger and slower than hand assembly: `hello.c` is about 2.4 KB.
- New ROM or OS code must not use zero page `$C0`–`$FF`.
- The monitor's `A`/`RUN`/`L` and `go65 file.c` do not compile C. Only the shell does.
