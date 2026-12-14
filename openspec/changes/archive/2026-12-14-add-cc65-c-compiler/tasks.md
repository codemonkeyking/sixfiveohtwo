# Tasks

## 1. Toolchain

- [x] 1.1 Add `CC65_VERSION := V2.19` and a `make cc65` target that clones cc65 at that tag, builds it, installs it into `tools/cc65/`, and writes a version stamp; add `tools/` to `.gitignore`. Verify: `tools/cc65/bin/cl65 --version` shows 2.19, and a second `make cc65` does nothing.
- [x] 1.2 Write ADR 0071, "Compile C with a pinned cc65 build". It covers the source build, the `go65` target, and the `$C0`–`$FF` zero-page reservation. Add it to `docs/adr/README.md` and the AGENTS.md record list. Verify: both index entries link to the file.

## 2. go65 target and runtime

- [x] 2.1 Write `lib/go65/go65.cfg`: a `LOADADDR` `.word $0800`, `MAIN` `$0800`–`$CFFF`, `ZP` `$C0`–`$FF`, and `__STACKSIZE__` `$0800`. Verify: linking an empty `main` gives an image that starts with `00 08`, and its map file shows ZP inside `$C0`–`$FF`.
- [x] 2.2 Write `lib/go65/crt0.s`. It zeroes BSS, sets `sp` to `$D000`, calls `initlib`, parses `ARGPTR` into `argc`/`argv` with `argv[0]` set to the command word, calls `main`, then `donelib` and RTS. `exit` takes the same path. Verify: the `cecho` scenario in 4.3.
- [x] 2.3 Write `lib/go65/io.s`: `open`, `read`, `write`, `close`, `remove`, and `__osmaperrno` over the syscalls in `include/os.asm`. fds 0–2 are the console through COUT/RDKEY, OS handles map to fd−3, and each handle has a 256-byte read-ahead buffer. Verify: the stdio scenarios in 4.3.
- [x] 2.4 Write `lib/go65/conio.s`: `cputc`, `cputs`, `gotoxy`, `wherex`, `wherey`, `clrscr`, `textcolor`, `bgcolor`, `kbhit`, and `cgetc` over the kernal. Verify: the hello and redirect scenarios in 4.3.
- [x] 2.5 Write `include/go65.h` and `lib/go65/kernal.s` (fastcall wrappers). Give every entry in `include/kernal.asm` a `k_` function, give the memory manager `mm_stash`/`mm_fetch`/`mm_fill`/`mm_move`/`mm_copy`, and `#define` the soft switches and `BANKSEL`. Verify: the `k_hplot` and `k_umul` scenarios in 4.3.
- [x] 2.6 Add a `make clib` target that assembles `lib/go65/*.s`, copies `none.lib` to `go65.lib`, `ar65 a`s the objects, and installs the lib, the cfg, and `go65.h` into `tools/cc65/go65/`. Make `test` and `bdd` depend on `cc65` and `clib`. Verify: `make clib` succeeds from a clean `tools/cc65/go65/`.

## 3. Host compile and shell

- [x] 3.1 Add `internal/cc` with `Compile(src, cc65Dir string) ([]byte, error)`. It runs `cl65` in a temporary directory with `-I <src dir>`, returns the image, and on error returns `cc65 not found: <dir>` or cl65's first error line. Add it to the `make test` coverage list. Verify: tests cover a good compile (`00 08` header), a syntax error, and a missing directory, each at 90% or more.
- [x] 3.2 Give `osfs.FS` a `Compiler` option. Route `.c` paths and `/bin/<name>.c` (after `.asm`) through it into the shared binary-load path, so a firmware write is refused and memory restored. Verify: `internal/osfs` tests with a fake compiler cover the lookup order, compile errors (`ENOEXEC` with the message), and memory left unchanged.
- [x] 3.3 Add the `-cc65 dir` flag to `cmd/go65`, falling back to `$GO65_CC65` and then `tools/cc65`, and wire `cc.Compile` into `osfs`. Pass `GO65_CC65` in `make run`. Verify: `cmd/go65` tests for flag and env resolution, plus `-h` output that lists the flag.

## 4. Examples, features, and CI

- [x] 4.1 Add `examples/hello.c` (`puts("HELLO")`), `examples/bin/cecho.c` (prints `argc` and its arguments), and `examples/bin/cplot.c` (hires pattern with `k_graph`/`k_hplot`, BRK frames, and returning on a key). Verify: each runs under `make run`.
- [x] 4.2 Add C test programs under `internal/cc/testdata/` for `k_umul`, `k_hplot`, zero-page preservation, stdio write/read-back, and `fopen` ENOENT. Verify: Go tests compile and run each on `computer` and assert memory and host files.
- [x] 4.3 Add `features/c-programs.feature` with the c-runtime and os-shell scenarios from the specs (`./hello.c`, redirect, `cecho one two`, a syntax error, asm-over-C precedence, and a missing toolchain). Verify: `make bdd` passes.
- [ ] 4.4 In `.github/workflows/pull-request-checks.yml`, add an `actions/cache` step for `tools/cc65`, keyed on `CC65_VERSION`, plus `make cc65 clib`, in the test and BDD jobs. Verify: a pull request run passes with a cold cache and again with a warm one.

## 5. Docs, deck, and integration

- [x] 5.1 Write `docs/c.md` (toolchain, memory layout, `go65.h`, stdio, and limits). Update `docs/os.md` (`.c` lookup and paths), `docs/memory-map.md` (`$C0`–`$FF` reserved for C), and the README. Verify: the links resolve.
- [x] 5.2 Update the deck slides `examples`, `os`, `glance` (ADR count), and `next` in `docs/deck/slides/`. Verify: render the deck with Playwright and check the layout. Ask before republishing the artifact.
- [x] 5.3 Integration: run `make test`, `make lint`, and `make bdd`. Verify: all three pass.
