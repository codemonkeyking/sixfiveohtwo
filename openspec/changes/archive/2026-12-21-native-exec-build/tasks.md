# Tasks

## 1. Host side

- [x] 1.1 Add `EBUILD` (200) and `FS.NativeBuild` to `internal/osfs`; in native mode `Exec` returns `EBUILD` with the resolved path for a `.asm` or `.c` file when `/bin/run`, `/bin/cc`, `/bin/asm` (and for C `/bin/cpp`, `/bin/mcc`) are images, else builds on the host.
- [x] 1.2 Put the resolved path into `IOBUF` in `serviceOS` for `EBUILD`; add `-build host|native` to `cmd/go65` with the headless default.
- [x] 1.3 Go tests: native mode returns `EBUILD` for a source, loads a binary, falls back when tools are missing, and host mode is unchanged.

## 2. Programs and shell

- [x] 2.0 Add `-o out` to `examples/bin/asm.c`, update its usage line and `features/asm.feature`; delta spec `native-assembler`.
- [x] 2.1 Write `examples/bin/cc.c`: `-E`, `-S`, `-u`, `-o`, stage selection by extension, `a.out` default, usage errors; it queues the stages.
- [x] 2.2 Write `examples/bin/run.c`: queue `cc -u -o name.img path`, then `./name.img args`.
- [x] 2.3 `rom/shell.asm`: on `EBUILD` queue `run <path> <args>` and return to the prompt loop; check the ROM stays under `$EDFF`.
- [x] 2.4 Name `EBUILD` in `include/os.asm` and `include/go65.h`.

## 3. Verify and document

- [x] 3.1 Godog scenarios: `cc -o`, default `a.out`, `-S`, `-u` with nothing changed, a failing stage stops the line, native run of `.asm` and `.c`, arguments, bootstrap fallback, headless default.
- [x] 3.2 Write ADR 0100, update the ADR index and AGENTS.md list, the os-shell docs and the deck slides `os`, `next`, `glance`; republish the deck.
- [x] 3.3 Run `make test`, `make lint`, `make bdd`.
