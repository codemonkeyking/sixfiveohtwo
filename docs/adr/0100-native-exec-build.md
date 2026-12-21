# 100. cc and run: building sources inside the machine

Date: 2026-12-21

## Status

Accepted

## Context

The shell ran a `.asm` or `.c` file by building it in Go: `osfs.assembleFile` called the host assembler and `osfs.compileFile` shelled out to cc65. `cpp`, `mcc` and `asm` already ran inside the machine (ADRs 0086, 0094–0096), so the host was the last tool between a source file and a running program. This is PR 2 of the plan in `openspec/changes/inventory-go-host-services`.

## Decision

- **`cc [-E] [-S] [-u] [-o out] file.c|file.asm`** (`examples/bin/cc.c`) is a compiler driver in the Unix and cc65 shape. It queues `cpp file.c > file.i`, `mcc file.i` and `asm -o out file.asm`; `-E` stops after the first, `-S` after the second, `-o` names the result (default `a.out`), and `-u` skips a stage whose output is not older than its input and every stage after one that runs. A full build keeps its intermediate files beside the source as `.name.i` and `.name.asm`, hidden so they never overwrite a hand-written `name.asm`; `-E` and `-S` leave the visible `name.i` and `name.asm`. There is no object format and no linker, so no `-c`. A program cannot run another program and wait (exec loads over the caller), so the stages are queued as `make` does (ADR 0095); the first stage that fails stops the rest.
- **`run path args`** (`examples/bin/run.c`) is the run-on-exec policy, like a shebang interpreter. It queues the stages `cc -u -o name.img path` would (the planning code is shared in `examples/src/cc/stages.c`, because a queued `cc` line would run its own stages after the image line) and then `name.img args`. The image is `name.img` rather than `name` because `Exec` prefers `/bin/name` over `/bin/name.asm`, which would hide later edits to the source.
- **`asm -o out`** writes the image to `out` instead of the source path without `.asm`. Without it, `asm x.asm` writes `x`, which the shell would pick over the source.
- **Native build mode** in `osfs.FS` (`NativeBuild`). `Exec` still resolves `/bin/name`, `.asm`, `.c` (or a path), but for a source file it returns `EBUILD` (200) with the root path in `IOBUF` when `/bin/run`, `/bin/cc` and `/bin/asm` (and for `.c` also `/bin/cpp` and `/bin/mcc`) are load images that Exec would accept (not below `$0800`, not in firmware); otherwise it builds on the host as before, so the toolchain bootstraps. The shell queues `run <path> <args>`. `Load`, the monitor and `mon` stay on the host.
- **`go65 -build host|native`.** Without it, `-headless` and every test use the host path and an interactive `-root` uses native.

## Consequences

- With the tools installed, running a program needs no host assembler or compiler. The first run of a program builds it; later runs reuse `name.img` until the source is newer. Whole-second file times can hide an edit made right after a build, and a changed `.include` does not make a stage stale.
- The shell echoes the queued lines (`run …`, `asm -o …`, the image path), as it does for `make`.
- `.overlay` and `GO` sources cannot be built natively (`asm` reports `unsupported`); use `-build host`. A source stage inside a pipeline or with a redirect in native mode loses the pipe.
- The shell ROM ends at `$E354`; `$E355`–`$EDFF` is free, so the `/bin` lookup (candidate row 6) can move into the shell in a later change.
- The host assembler and cc65 stay: they are the reference `asm` is tested against and the bootstrap.
