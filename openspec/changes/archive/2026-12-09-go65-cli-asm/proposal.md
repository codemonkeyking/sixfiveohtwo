# Proposal

## Why

`go65` only starts the resident monitor at `$F000`. Running a host `.asm` file means using `./examples` or typing monitor commands. Operators need standard `-h`/`-help` and a way to assemble, load, and GO one or more assembly files, then land in the monitor at the program counter where that run stopped.

## What Changes

- `go65` accepts Go `flag` help (`-h`, `-help`) and prints usage on stdout, then exits 0.
- Positional arguments are `.asm` paths: assemble each into the same 64KiB map, then execute from the first origin (default `$0C00` if none is set).
- After that run stops, `go65` starts the resident monitor without resetting PC to `$F000`, so `R` shows the stop address.
- No-argument `go65` still starts the monitor at `$F000`.
- **BREAKING** (argv only): `go65` now parses flags and file operands. Typed stdin is still not a host command parser.
- README documents `go65 -h` and `go65 examples/hello.asm`.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `go-host`: `go65` help flags, assemble/load of `.asm` operands, GO, then monitor at the stop PC.
- `project-readme`: document help and loading assembly files through `go65`.

## Impact

`cmd/go65`, `internal/load` if origin is returned, unit tests on `cmd/go65`, README, optional ADR for the launch argv contract. Processor decode is unchanged. `./examples` can stay as the framed BRK demos.
