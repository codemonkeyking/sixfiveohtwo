# Design

## Context

See proposal.md. `cmd/go65` ignores argv, builds `computer.New`, sets `PC` to `$F000`, and `monitor.Start`. Stdin is keys, not a host REPL. `internal/load.File` already assembles a path; `assemble.Assemble` tracks origin internally. `monitor.Attach` snapshots CPU state (including PC) into the register display, then sets `PC` to `$F000`. `examples/hello.asm` uses `BRK` as a frame yield and `RTS` when finished.

## Goals / Non-Goals

**Goals:**

- Parse argv with the Go `flag` package only (`-h`/`-help` plus remaining `.asm` paths).
- Load then GO, then `monitor.Start` so `R` shows the stop PC via Attach’s snapshot.
- Keep monitor command parsing in ROM.

**Non-Goals:**

- Replacing `./examples` framed BRK playback.
- New modules or flag libraries.
- Changing opcode decode.

## Decisions

### 1. `flag` in `cmd/go65`

Use `flag.CommandLine` with `ContinueOnError` or default usage so `-h`/`-help` print on stdout and return without `computer.New`. Remaining args are file paths. Alternative: hand-rolled `-h` only — rejected; stdlib already does this.

### 2. Origin from assemble

Have `assemble.Assemble` (or `load.File`) return the first origin written, default `$0C00` (`load.Program`). GO from the first file’s origin. Later files overlay the same map. Alternative: always `$0C00` — rejected; files may set `* =`.

### 3. Hosted GO, resume BRK until RTS

`computer.CallFromMemory` from that origin with hosted options (CHROUT/RDKEY). On `brk`, `computer.RunHosted`/`RunFromMemory` from the current PC until `rts` or a hard stop (`unknown`). That lets `hello.asm` finish instead of dropping in at the first `BRK`. Leave `CPU.PC` at the stop, then `monitor.Start` (do not assign `$F000` first; Attach does). Alternative: stop at first BRK — rejected for hello completion.

### 4. Errors

Failed read/assemble: print error, exit 1, skip Start. `Assemble` already leaves memory unchanged on encode failure.

### 5. ADR

Add ADR 0044: launch may parse argv (help and `.asm` paths); stdin is still not a command parser. Update `docs/adr/README.md`.

## Risks / Trade-offs

- [ttt.asm never RTS] → Hosted RDKEY still works; Ctrl+C/quit is the way out, same as a looping GO.
- [hello takes many BRK slices] → Same as `./examples hello`, without terminal redraw.
- [Tests that scan `main.go` for `monitor.Start`] → Keep that call; add tests for `flag` help and a tiny `.asm` (LDA/RTS), not full hello.

## Migration Plan

Ship on `main`. No-arg `go65` unchanged. Document `go65 examples/hello.asm`. Rollback is revert.

## Open Questions

None.
