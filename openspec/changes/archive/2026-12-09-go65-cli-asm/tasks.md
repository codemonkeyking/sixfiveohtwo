# Tasks

## 1. Assembler origin

- [x] 1.1 Return the first origin from `assemble.Assemble` (default `$0C00`) and expose it through `load.File` / `load.Source`; verify `internal/assemble` and `internal/load` tests assert origin for `* = $0C00` and a missing origin

## 2. go65 argv

- [x] 2.1 Parse argv with `flag` so `-h`/`-help` print usage naming `.asm` operands and exit 0 without `computer.New`; verify `cmd/go65` tests capture that usage
- [x] 2.2 Load each remaining path in order, GO from the first origin with hosted `CallFromMemory`, resume `brk` until `rts`/`unknown`, leave PC at the stop, then `monitor.Start` without assigning `$F000`; verify a temp LDA/RTS file loads, runs, and the snapshot PC is the stop, and a bad file errors without Start
- [x] 2.3 Keep no-arg TTY launch at `$F000` and no host parsing of examine/deposit; verify existing `cmd/go65` session tests still pass

## 3. Docs

- [x] 3.1 Add ADR 0044 (launch argv: help and `.asm` paths; stdin is still keys) and an index row; verify `docs/adr/README.md` lists 0044
- [x] 3.2 Document `go65 -h` and `go65 examples/hello.asm` in `README.md`; verify those commands appear in the Run section

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd` and verify they pass
