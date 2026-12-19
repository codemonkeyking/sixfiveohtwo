# Proposal

## Why

Backlog item 4. C programs compile only on the host, through cc65. The long-term goal is a C compiler that runs on the 6502 itself and can compile its own source. This first step builds that compiler, `mcc`, far enough to compile a hello world that uses a stdio library. It sits alongside cc65 until it can replace it.

## What Changes

- `mcc`, a `/bin` program written in C. It is built with cc65 today and with itself later. `mcc file.c` runs inside the machine and writes `file.asm` next to the source.
- The generated assembly runs with the shell's existing `./file.asm`. Library code is pulled in with `.include`, so there is no link step.
- A mini-C subset: functions with parameters, `int`, `char` and pointer locals, assignment, `+` and `-`, calls, `return`, and integer, character and string literals.
- A mini-C library in the mounted root at `/lib/mcc/`: `stdio.h` with `putchar`, `puts` and `printf` (`%d`, `%s`, `%c`, `%%`), and its runtime in assembly.
- An `.include` path that starts with `/` resolves from the mounted root, so generated files can find `/lib/mcc/` from any directory.
- Output goes to `file.asm.tmp` and is renamed over `file.asm` with C `rename()` (the `SYSRENAME` syscall behind `mv`, ADR 0085) only after a clean compile. Errors print as `file:line: message`, remove the temporary file and leave `file.asm` as it was.

## Capabilities

### New Capabilities
- `mini-c`: the native mini-C compiler, its language subset, its library, and its output.

### Modified Capabilities
- `os-shell`: adds that an `.include` path starting with `/` resolves from the mounted root.

## Impact

- New `examples/bin/mcc.c` and `examples/src/mcc/` (compiler), `examples/lib/mcc/` (headers and runtime).
- `internal/assemble` and `internal/osfs` (root-absolute includes).
- No change to cc65 support, the kernal, or ROM.
- ADR 0086, `docs/mini-c.md`, README, `docs/os.md`, `docs/memory-map.md`, `docs/backlog.md`, and the deck slides `examples`, `os`, `glance` and `next`.
