# Tasks

## 1. Host assembler

- [x] 1.1 Accept `'c'` in `parseNumber` and make `stripComment` and operand/`.byte` splitting literal-aware (`internal/assemble/assemble.go`)
- [x] 1.2 Add Go tests: `'H'`, `' '`, `','`, `';'`, `'"'`, `'''`, and failures for `''`, `'HI'`, `'é'`

## 2. Native assembler

- [x] 2.1 Fold `'c'` into `$XX` in `rawline` (`examples/src/asm/read.c`) so `number` in `enc.c` needs no change
- [x] 2.2 Report malformed literals as `file:line: message` and write no image

## 3. Parity and docs

- [x] 3.1 Add a scenario to `features/asm.feature` that assembles a literal-heavy source and checks the image matches the host
- [x] 3.2 Add a malformed-literal scenario for both assemblers
- [x] 3.3 Update the accepted-syntax text in `docs/` where the assembler syntax is described; the status deck needs no change unless `glance` numbers move
- [x] 3.4 Run `make test`, `make lint`, and `make bdd`
