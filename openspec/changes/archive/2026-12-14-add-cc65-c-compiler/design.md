# Design

## Context

The shell loads programs through `osfs.FS.Exec`/`Load`. A `.asm` file goes to `assembleFile`, and any other file goes to `loadBinary`, which reads a 2-byte load address and refuses writes to `$D000`+ (ADR 0064, 0066). Programs load at `$0800`. Zero page `$00`–`$BF` is taken in spots by the kernal, monitor, shell, and syscalls; `$C0`–`$FF` is unused. The OS syscalls move data 256 bytes at a time through `IOBUF` `$0400`. cc65 is not installed and mise has no package for it.

## Goals / Non-Goals

**Goals:**
- Build the same cc65 version on every machine and in CI.
- Reuse cc65's stock C library: string, ctype, stdlib, malloc, printf, and stdio. Write only the machine layer: startup, low-level I/O, and conio.

**Non-Goals:**
- Running `.c` from the monitor's `A`/`RUN`/`L` or from `go65 file.c` without `-root`. Only the shell compiles C in this change.
- Writing a C compiler in Go, or compiling C on the 6502.
- Floating point (cc65 has none).
- Loading C programs anywhere but `$0800`.

## Decisions

1. **Pinned source build: `make cc65`.** Clone cc65 at a pinned tag (`CC65_VERSION := V2.19` in the Makefile), run `make` with `PREFIX`, and install into `tools/cc65/`. A stamp file holds the version, so a second run does nothing.
   - Alternatives rejected: brew/apt (versions drift) and mise (no plugin).
   - CI uses `actions/cache` keyed on the version in its test and BDD jobs.

2. **One install directory.** `make clib` assembles the `go65` runtime from `lib/go65/` and installs `go65.lib`, `go65.cfg`, and `go65.h` into `tools/cc65/go65/`.
   - Then `-cc65 dir` (or `$GO65_CC65`) is the only path the host needs.
   - `make test` and `make bdd` depend on `cc65` and `clib`, so coverage and BDD always have the toolchain.

3. **Build go65.lib from cc65's `none.lib`.** Copy `none.lib`, then `ar65 a` our modules over it. Ours are `crt0`, `open`/`read`/`write`/`close`/`remove`/`_osmaperrno`, the conio routines, and the kernal and memory-manager wrappers.
   - cc65's `fopen`/`fread`/`printf` already call `open`/`read`/`write`, so stdio works without porting it.
   - Alternative: write a minimal libc from scratch. Rejected: more code, and C programs would behave less like standard C.

4. **Low-level I/O over the syscalls.**
   - fds 0, 1, and 2 are the console. `write` sends each byte through COUT, and `read` takes keys through RDKEY (with echo and line editing, like `cat`), so redirection (ADR 0068) works unchanged.
   - Other fds map to the OS handles 0–3, shifted by 3.
   - `read` keeps a 256-byte read-ahead buffer per OS handle (1 KiB of BSS), because `SYSREAD` always fills up to 256 bytes. `write` copies 256-byte chunks into `IOBUF` and calls `SYSWRITE`.
   - Paths are copied to a NUL-terminated buffer, and their address is passed in `PATHPTR`.

5. **Linker config `go65.cfg`.**
   - A `LOADADDR` segment emits `.word $0800`, then `HEADER`/`STARTUP`/`CODE`/`RODATA`/`DATA`/`BSS` follow in `MAIN` `$0800`–`$CFFF`.
   - `__STACKSIZE__` defaults to `$0800`, at the top of `MAIN`, so the stack starts at `$CFFF`.
   - The `ZP` segment is `$C0`–`$FF`, which holds cc65's ~26 bytes of runtime registers. Kernal scratch (`$00`–`$09`) cannot clobber C state.

6. **Host compile in `internal/cc`.**
   - `cc.Compile(srcPath, cc65Dir string) ([]byte, error)` runs `cl65 -t none -C go65.cfg -I <go65 include> -I <src dir> -O -o <tmp>/a.out <src> go65.lib` with `os/exec` in a `os.MkdirTemp` directory and returns the image.
   - Errors return cl65's first stderr line.
   - `osfs` does not import `internal/cc`. It takes a `Compiler func(hostPath string) ([]byte, error)` option, and `cmd/go65` wires it in (dependency inversion, as in AGENTS.md). The `.c` branch in `execPath` and `Exec` hands the bytes to the same load path as `loadBinary`, so the firmware refusal and restoring memory on error are shared.

7. **`go65.h` naming.**
   - `k_` functions per kernal entry (`k_chrout`, `k_plot(x, y)`, `k_hplot(x, y, c)`, `k_umul`, …) and `mm_` helpers for the memory manager.
   - Hardware registers use `#define` names that match `include/kernal.asm` (`BANKSEL`, `RAMRDO`, …) as `(*(volatile unsigned char*)0xD070)`.
   - Wrappers are `__fastcall__` assembly in `lib/go65/kernal.s`.

8. **ADR 0071** records the decision to depend on cc65, why it is a source build, and the `$C0`–`$FF` zero-page reservation. `docs/memory-map.md` notes that reservation.

## Risks / Trade-offs

- [First `make test` builds cc65, about 1–2 minutes] → The stamp file and the CI cache make later runs instant.
- [Building cc65 needs a host C compiler and make] → It is already present on macOS with Xcode CLT and on the Ubuntu runners. `make cc65` prints a clear error if `cc` is missing.
- [cc65 V2.19 is from 2020; snapshots are newer] → Pin the tag for reproducibility. Moving to a later commit is a one-line change to `CC65_VERSION`.
- [C programs are larger and slower than hand assembly] → Accepted. Assembly stays the default for ROM and examples.
- [A future ROM or OS feature may take zero page `$C0`+] → The ADR and the memory map mark the range as reserved for C.
- [Compiling on every run of a `.c` command is slow] → Accepted for now. A precompiled binary in `/bin` still takes precedence.
