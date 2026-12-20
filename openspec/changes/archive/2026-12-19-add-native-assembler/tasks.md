# Tasks

## 1. Reference behavior

- [x] 1.1 Read `internal/assemble/assemble.go` (`encodeOp`, `classifyOperand`, `expandMacros`, `emitBytes`) and note quirks and the gap and backward-origin rule as comments at the top of `examples/src/asm/enc.c`; verify by listing each quirk with its covering test name in the same comment.
- [x] 1.2 Generate the mnemonic and mode table from `internal/cpu/opcode` into `examples/src/asm/optab.c` and add a Go test that fails when any row differs from the registry (`go test ./internal/assemble`).

## 2. Assembler

- [x] 2.1 Write the lexer, value parser (`$hex`, decimal, label, `<`, `>`, `+offset`) and symbol table in aux bank 2; verify with a Godog scenario that assembles a file of `=` names and labels and checks the bytes.
- [x] 2.2 Write the encoder for every mnemonic and addressing mode, the zero-page sizing rule, and branch offsets with the range error; verify with a scenario per mode against the host assembler's bytes.
- [x] 2.3 Write `.org`, `* =`, `.byte`, `.text`, macros and `.include` (relative, root-absolute, depth and cycle checks); verify with scenarios for each and for the `file:line: message` errors.
- [x] 2.4 Write the main program: argument and `.asm` check, two passes, temporary file, rename, usage line, and `unsupported: .overlay` / `GO`; verify with the scenarios "Assemble hello", "Wrong extension", "Undefined label", "Overlay refused".

## 3. Equivalence and integration

- [x] 3.1 Add a Go test that assembles every `.asm` in `examples/` and `mcc`'s output for each mini-C sample with both the host assembler and `asm` (through the headless shell) and compares origin and bytes; `make test` passes.
- [x] 3.2 Build `asm` with `mcc` (`cpp bin/asm.c > bin/asm.i`, `mcc bin/asm.i`) and check the result assembles `crt.asm`-based programs to the same image; if it does not fit, add `-overlay` and say so in the ADR.
- [x] 3.3 Scenario: `asm bin/cpp.asm` then `cpp` runs from `bin/cpp`; verify it produces the same output as the cc65-built `cpp` on `macros.c`.
- [x] 3.4 Write ADR 0096 and add it to `docs/adr/README.md` and the `AGENTS.md` list; update the deck slides (`glance` counts, `next`, `examples` or `os`) and republish the artifact per `AGENTS.md`.
- [x] 3.5 Run `make test`, `make lint` and `make bdd`; all pass.
