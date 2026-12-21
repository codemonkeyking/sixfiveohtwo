# Proposal

## Why

Running a `.asm` or `.c` program from the shell is still built by Go: `osfs.assembleFile` calls the host assembler and `osfs.compileFile` shells out to cc65. `asm`, `cpp`, `mcc` and `make` already exist inside the machine (ADRs 0086, 0094–0096), so the last host tool between source and a running program can go. This is PR 2 of `inventory-go-host-services` (rows 1, 2, 6). The shape follows the Unix and cc65 convention: a compiler driver that runs the stages, and a separate policy that runs a source on exec.

## What Changes

- Add **`cc`** (`examples/bin/cc.c`, mini-C), a compiler driver like `cc` or `cl65`: `cc [-E] [-S] [-u] [-o out] file.c|file.asm`. It runs `cpp`, `mcc` and `asm` for the stages the input needs. `-E` stops after preprocessing, `-S` after compiling to assembly, `-u` skips stages whose output is newer than their input, `-o` names the result (default `a.out`). There is no object format and no linker, so there is no `-c`.
- Add **`run`** (`examples/bin/run.c`), the run-on-exec policy: `run path args` queues `cc -u -o name.img path`, then `./name.img args`.
- Add a **native build mode** to `osfs.FS`. In it, `Exec` resolves `/bin/name`, `.asm`, `.c` as today, but for a source file it returns a new error `EBUILD` with the resolved path in `IOBUF`. The shell queues `run <path> <args>`.
- The host path stays as it is and stays the default for `-headless` and tests. Interactive `go65 -root` uses native mode; `-build host|native` overrides either.
- Native mode falls back to the host path while `/bin/asm` (and for C `/bin/cpp`, `/bin/mcc`), `/bin/cc` and `/bin/run` are not images, so the first build of the toolchain still works.
- Row 6 only in part: the `/bin` lookup stays in `Exec`, to keep this change small; the shell ROM has about 2.7 KB free (`$E355`–`$EDFF`), so a later change can move it.

## Capabilities

### New Capabilities
- `cc-driver`: the `cc` command and its stages and flags.
- `native-run`: running a `.asm` or `.c` file from the shell with `run`, `cc` and the image.

### Modified Capabilities
<!-- None: os-shell behavior is unchanged when the host path is used. -->

## Impact

`rom/shell.asm` (handle `EBUILD`), `internal/osfs` (mode and errno), `cmd/go65` (flag), `examples/bin/cc.c` and `run.c`, `include/os.asm` and `include/go65.h` (error name), features, a new ADR 0100 and the ADR index, and the deck slides `os`, `next`, `glance`.
