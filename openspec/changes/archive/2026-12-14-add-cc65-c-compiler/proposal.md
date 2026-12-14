# Proposal

## Why

Every program for the simulator is hand-written 6502 assembly. Games and demos such as `orbits`, `life`, and `mandel` would be quicker to write in C. cc65 is the standard 6502 C compiler, and it can target a custom machine through a linker config and a small runtime. This change gives C programs the same memory map, kernal routines, and OS syscalls that `.asm` programs use.

## What Changes

- A `make cc65` target builds a pinned cc65 release from source into a git-ignored `tools/cc65/`. CI builds the same version and caches it.
- A custom cc65 target, `go65`, lives in `lib/go65/`. It provides:
  - a linker config: load-image header, code at `$0800`, a C stack below `$D000`, and zero page in a free range;
  - a `crt0` startup that returns to the shell with RTS and passes `ARGPTR` to `main(argc, argv)`;
  - the runtime library `go65.lib`.
- `include/go65.h` declares C bindings for every kernal entry in `include/kernal.asm`, the soft switches and memory manager, and the OS syscalls in `include/os.asm`.
- The runtime has conio-style text output (`putchar`, `gotoxy`, `textcolor`, `clrscr`, `cgetc`) over CHROUT, COUT, PLOT, and RDKEY. It also has stdio (`fopen`, `fread`, `fwrite`, `fgets`, `fclose`, `printf`, `puts`) over the syscalls, and `malloc` from the cc65 library.
- The OS shell runs C source by path (`./hello.c`) and as `/bin/<name>.c`. The host compiles the file with the pinned `cl65`, then loads the image as it loads a binary. A compile error prints `name: <cl65 message>`.
- New examples: `examples/hello.c` and one graphics C example (`examples/bin/cplot.c`).
- A new ADR records the external toolchain choice. AGENTS.md says Go modules need an ADR; a host C toolchain built from source does too.

## Capabilities

### New Capabilities
- `c-toolchain`: the pinned cc65 build, how the host finds `cl65`, and how a `.c` file becomes a load image.
- `c-runtime`: the `go65` cc65 target: memory layout, startup and exit, `go65.h` kernal, hardware, and syscall bindings, conio text, and stdio over the syscalls.

### Modified Capabilities
- `os-shell`: a command looks up `/bin/<name>.c` after `/bin/<name>.asm`. A path ending in `.c` is compiled and then run, and a compile error is reported.

## Impact

- New: `lib/go65/` (cfg, crt0, runtime `.s`/`.c`), `include/go65.h`, `internal/cc/` (host wrapper around `cl65`), `examples/hello.c`, `examples/bin/cplot.c`, `docs/c.md`, and ADR 0071.
- Changed:
  - `internal/osfs` Exec/Load: handle `.c`;
  - `cmd/go65`: a `-cc65 dir` flag, defaulting to `$GO65_CC65`, then `tools/cc65`;
  - `Makefile`: `cc65`, `clib`, and C example targets;
  - `.gitignore`: `tools/`;
  - the CI workflow: build and cache cc65 before tests and BDD;
  - `docs/os.md`, `docs/memory-map.md`, and README.
- Dependency: cc65, an external host toolchain (zlib license), built from a pinned tag. It is not a Go module. Go code calls it with `os/exec`.
- Deck: the `examples`, `os`, `glance`, and `next` slides.
