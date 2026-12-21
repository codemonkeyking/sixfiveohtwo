# Design

## Context

See proposal.md. Observed:

- `osfs.Exec` (`osfs.go:432`) resolves `/bin/name`, `.asm`, `.c`; `assembleFile` and `compileFile` build on the host and load the result. Overlay segments only come from the host assembler.
- `make` and the shell queue exist (ADR 0095): a program queues lines through `SYSQUEUE`, the shell runs them when it returns, and a nonzero `EXITST` stops the rest.
- `asm` writes a load image and a `.tmp` rename; it rejects `.overlay` and `GO`. `mcc` and `cpp` read and write files the same way.
- **The shell ROM ends at `$E354`**, and `$E355`–`$EDFF` is free (about 2.7 KB; the kernal's LINE and HCHAR bodies sit at `$EE00` and `$EF00`). An earlier draft of this plan took `$EF9F`–`$EFFF` as the headroom and was wrong.

## Goals / Non-Goals

**Goals:** a Unix-shaped `cc` driver; run `.asm` and `.c` natively from the shell; keep the host path unchanged for `-headless` and tests; keep the shell change small.

**Non-Goals:** overlays and `GO` in `asm`; moving `/bin` lookup into the shell (candidate row 6, see below); detecting changes in `.include` files; removing the host assembler or cc65.

## Decisions

- **`cc` queues its stages.** A program cannot run another program and wait (`exec` loads over the caller), so `cc` queues `cpp x.c > x.i`, `mcc x.i`, `asm -o out x.asm` with `go65_queue`, as `make` does (ADR 0095). Stage failure is seen by the shell's exit-status check, not by `cc`.
- **`asm` gains `-o out`** (`asm [-o out] file.asm`; the default output is unchanged). Without it `asm x.asm` writes `x`, which `Exec` prefers over `x.asm`, and could overwrite a file of that name. The usage line changes to `usage: asm [-o out] file.asm`.
- **`cc` is a driver, not a policy.** It has the Unix shape (`-E`, `-S`, `-o`, default `a.out`) and always runs every stage unless told `-u`. It does not run the result, which keeps it usable from a Makefile and from `make`. There is no `-c`: no object format exists, and `asm` writes a flat image, so there is nothing to link.
- **`run` is the run-on-exec policy.** Like a shebang interpreter or `go run`, it turns "execute a source" into `cc -u -o name.img path` plus `./name.img args`. It is a small separate program so `cc` stays Unix-shaped, and so the shell's only job is to hand it the path and arguments.
- **Shell change is small:** on `EBUILD` queue `run <path> <ARGPTR text>` (about 75 bytes) and go on. Alternative considered: step logic in `shell.asm`; rejected because the shell stays small and the logic is shared with `cc`, not because of ROM space. Alternative: `build` as one program that does both; rejected because it mixes the driver and the policy.
- **The image is `name.img`, not `name`.** `Exec` prefers `/bin/name` over `.asm`, so an image called `name` would hide later source edits. `name.img` is never looked up by `Exec`.
- **Intermediates stay, hidden.** A full build keeps `.name.i` and `.name.asm` (as `-save-temps`) because `-u` needs them for its time checks; the dot keeps them from overwriting a hand-written `name.asm` beside `name.c`. `-E` and `-S` keep the visible names, because there the file is the requested result.
- **"Installed" means loadable.** `Exec` counts a tool as installed only when its file is a load image above `ProgramBase` and clear of firmware, so an image built too large (as `mcc` built by `mcc` without overlays) does not switch native mode on and break every build.
- **Resolution stays in Go for now (row 6).** `Exec` already resolves the three candidates and returns the path; moving it needs a stat loop in ROM, which fits, but keeps this change small. A follow-up can move it.
- **Mode lives in `osfs.FS`** (`NativeBuild bool`), set by `cmd/go65` from `-build`. A new `EBUILD` errno (200) carries "run this source through `run`"; `IOBUF` holds the resolved path. In host mode nothing changes.
- **Fallback for bootstrap:** `Exec` only returns `EBUILD` when `/bin/run`, `/bin/cc` and `/bin/asm` (and for `.c` also `/bin/cpp`, `/bin/mcc`) are images; otherwise it builds on the host as before. `make` over `examples/` produces the tool images.
- **Failure model:** each tool writes `.tmp` then renames and sets `EXITST` on failure; `cc` exits nonzero on a failed stage, so the queue stops (ADR 0095).
- **Staleness reuses `make`'s rule** (output missing or older than input, whole-second times) but not `make` itself: `cc -u` checks two or three fixed pairs, so no Makefile is needed.

## Risks / Trade-offs

- Native builds are slow in simulator cycles (ADR 0096); `.img` caching makes only the first run slow.
- A changed `.include` or library does not mark a stage stale under `-u`; drop `-u` (`cc`) or `rm name.img` forces a rebuild. Documented, not solved.
- Overlay-mode sources (the `mcc -overlay` self-compile) cannot build natively; use `-build host`.
- `.i`, `.asm` and `.img` files appear beside sources in the mounted root.
- The queue holds 16 lines; `run` queues two.
- Two new `/bin` programs must exist as images before native mode turns on; until then the fallback hides them.

## Open Questions

None.
