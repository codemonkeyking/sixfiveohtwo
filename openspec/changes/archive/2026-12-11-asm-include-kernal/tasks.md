# Tasks

## 1. Assembler include

- [x] 1.1 Expand `.include "path"` relative to the including file (nested, cycle, missing) in `internal/assemble`, with file-based assemble from `load.File`; string `Source` with a relative include fails without writing. Verify `TestIncludeSplicesEquals`, `TestIncludeMissingFails`, `TestIncludeCycleFails` in `internal/assemble`.
- [x] 1.2 Keep `go65` multi-file argv as independent loads. Verify existing `cmd/go65` load tests still pass.

## 2. Kernal include and examples

- [x] 2.1 Add `include/kernal.asm` with comments and `=` names for jump table, RDKEY, and kernal ZP (`KCLS`, `PACKCOL`, `KEYLAT`, …). Verify a temp program that includes it assembles `JSR KCLS` to `$FFE7`.
- [x] 2.2 Point every `examples/*.asm` at `../include/kernal.asm` and drop duplicate kernal/ZP hex; keep program-local constants. Verify `make hello`, example assemble tests, and `TestLifeExampleAssembles`.
- [x] 2.3 Comment `include/kernal.asm` and example file headers plus each named routine/table. Verify by reading those files.

## 3. ADR and docs

- [x] 3.1 Add `docs/adr/0049-documented-asm-includes.md` (Accepted; comments, common includes, named constants; 3-letter `=` ban) and list it in `docs/adr/README.md`. Verify the index links 0049.
- [x] 3.2 Name `.include` and `include/kernal.asm` in README; cite ADR 0049 in AGENTS.md. Verify README grep for those strings.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd` and verify they pass.
