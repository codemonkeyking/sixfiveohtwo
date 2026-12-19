# Tasks

## 1. Root-absolute includes

- [x] 1.1 Give `assemble.AssembleChecked` a root directory: a `/` path is cleaned, joined to it and checked as now; tests for nesting, `/..`, and no root.
- [x] 1.2 Pass the mounted root from `osfs.assembleFile`; test the `os-shell` scenarios.

## 2. Library

- [x] 2.1 `examples/lib/mcc/crt.asm`: zero page names, SP setup, `JSR F_main`, RTS, and the push, pop, frame and add/subtract helpers the code generator calls.
- [x] 2.2 `examples/lib/mcc/stdio.h` and `stdio.asm`: `putchar`, `puts`, `printf` with `%d %s %c %%`, through KCOUT.

## 3. Compiler

- [x] 3.1 `bank.c`: append to and flush the bank 3 literal pool, failing at 64 KiB.
- [x] 3.2 `lex.c`: tokens, literals and escapes, line numbers, and `#include` with `<>` and `""` (each system `.asm` included once).
- [x] 3.3 `sym.c`: functions, parameters and locals with frame offsets; undeclared names are errors.
- [x] 3.4 `gen.c` and `parse.c`: the subset's declarations, statements and expressions, emitting the convention in the design.
- [x] 3.5 `examples/bin/mcc.c`: usage, path check, the compile into `file.asm.tmp`, `rename()` over `file.asm` on success, and `remove()` of the temporary file after a `path:line: message` error.

## 4. Tests

- [x] 4.1 `features/mini-c.feature`: hello, the printf conversions, locals and nested calls, a missing header, an unsupported statement leaving `.asm` unchanged, no argument, and two runs in a row.
- [x] 4.2 Run each generated program from 4.1 and check that zero page outside `$C0`–`$FF` and the `$A0`–`$AF` slots are unchanged.

## 5. Docs and checks

- [x] 5.1 ADR 0086, plus `docs/adr/README.md` and the AGENTS.md list.
- [x] 5.2 `docs/mini-c.md` (usage, subset, convention, library, limits); README, `docs/os.md` (root includes), `docs/memory-map.md` (bank 3 use while mcc runs).
- [x] 5.3 Deck slides `examples`, `os`, `glance` and `next`; remove item 4 from `docs/backlog.md`.
- [x] 5.4 Run `make test`, `make lint` and `make bdd`; compile and run hello with `go65 -headless -root examples` and look at the screenshot.
