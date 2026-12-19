# Tasks

## 1. Runtime helpers

- [x] 1.1 `examples/lib/mcc/crt.asm`: `MCFPADD` (MCAC = frame pointer + A), `MCDBL`, `MCHALF`, `MCLOW` (zero the high byte), and a scaled add `MCADDS` for `int + pointer`; check with a hand-written `.asm` run in the shell.
- [x] 1.2 `crt.asm`: `MCLDB`, `MCLDW` (load through the address on top of the soft stack, no pop) and `MCSTB`, `MCSTW` (store and pop, `MCAC` keeps the stored value, zero-extended for bytes); check with a hand-written `.asm` that round-trips a byte and a word.
- [x] 1.3 `crt.asm`: unsigned compares `MCULT`, `MCUGT`, `MCULE`, `MCUGE`; check `$C000 < $D000` and `$0001 > $0000` in a hand-written `.asm`.

## 2. Types, scopes and lvalues

- [x] 2.1 `sym.c`: variables carry a type byte, blocks open and close a scope (names hidden at the end of a block, slots never reused), declarations may repeat a name only in an inner scope, functions record a return type; check `go test` of an `mcc` run on a shadowing sample.
- [x] 2.2 `gen.c` and `parse.c`: emit `FS_<name> = n` at the end of a function and use it in the prologue, the epilogue and every parameter offset; check that a function declaring locals after its first statement still reads its parameters.
- [x] 2.3 `parse.c`: an expression type and a pending lvalue; `rvalue()` at every consumer; `assign()` for `=`, replacing the `exprstart` hack; check the existing mini-C scenarios still pass.

## 3. Operators

- [x] 3.1 `parse.c`: the nine compound assignments, for variables first; `++`/`--` prefix and postfix; check `x += 3`, `x <<= 2`, `i++ + i++` style outputs against the spec scenarios.
- [x] 3.2 `parse.c` and `gen.c`: unary `*`, `&`, `p[i]`, pointer `+`/`-`, `p - q`, unsigned pointer comparisons, assignment, compound assignment and `++`/`--` through memory lvalues; check `swap(&a, &b)`, `s[1]` and `*p++` on a string.
- [x] 3.3 `parse.c`: the comma operator and `sizeof` (type or expression, no code emitted for the expression); check `sizeof(int)`, `sizeof x`, `sizeof(char*)` and `(a = 1, b = 2, a + b)`.

## 4. Statements

- [x] 4.1 `lex.c`, `parse.c`: declarations anywhere, `int a, *b = 0;`, an initializer, and `for (int i = 0; ...)`; remove the keywords from the unsupported list; check an error for a use after the block ends.
- [x] 4.2 `parse.c`, `gen.c`: `while`, `do`/`while`, `for` (empty clauses allowed), the break and continue label stack, `break`/`continue` errors outside a loop; check the loop scenarios.
- [x] 4.3 `parse.c`, `gen.c`: `switch`, `case`, `default`, fall-through and `break`; check duplicate-case, two-default, and `case` outside `switch` errors, and a `continue` inside a `switch` inside a loop.
- [x] 4.4 Measure the `mcc` image after the parser changes and confirm it still fits below `$C800` with room for the stack.

## 5. Tests and samples

- [x] 5.1 `examples/mcc/loops.c`, `switch.c` and `pointers.c`: samples for each feature; each prints one line per rule.
- [x] 5.2 `features/mini-c.feature`: scenarios for compound assignment, `++`/`--`, comma, `sizeof`, pointers, loops, `switch`, scoping and the new errors; run `go test ./features` and see them pass.

## 6. Docs and checks

- [x] 6.1 ADR 0088, plus `docs/adr/README.md` and the AGENTS.md list.
- [x] 6.2 `docs/mini-c.md`, the README line, and the deck slides `examples`, `next` and `glance` (ADR count); render the slides to check they fit.
- [x] 6.3 Run `make test`, `make lint` and `make bdd`; compile and run the three samples with `go65 -headless -root examples`.
