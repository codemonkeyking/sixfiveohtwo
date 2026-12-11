# Tasks

## 1. WRAP kernal

- [x] 1.1 Add WRAP in `rom/kernal.asm` (body plus `* = $FFCF` JMP) with pointer `$0E`/`$0F`, X/Y origin, A last column (`$00` → 79). Verify `TestWrapShortLine`, `TestWrapBreaksOnSpace`, `TestWrapNewline0A`, `TestWrapLongWord` in `internal/computer` (or the existing kernal test package).
- [x] 1.2 Name `KWRAP` and `TXTPTR`/`TXTPTRH` in `include/kernal.asm`. Verify `JSR KWRAP` assembles to `$FFCF`.

## 2. Docs and example

- [x] 2.1 Add ADR 0050 and list it in `docs/adr/README.md` and AGENTS.md. Verify the index links 0050.
- [x] 2.2 Document WRAP in `docs/kernal.md` and name WRAP `$FFCF` in README. Verify README grep for `$FFCF`.
- [x] 2.3 Print `examples/lorem.asm` through `KWRAP` (named constants). Verify `TestExamplesAssemble` still passes.

## 3. Integration

- [x] 3.1 Run `make test`, `make lint`, and `make bdd` and verify they pass.
