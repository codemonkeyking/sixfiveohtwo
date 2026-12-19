# Tasks

## 1. Runtime helpers

- [x] 1.1 `examples/lib/mcc/crt.asm`: `MCMUL`, `MCDIV`, `MCMOD` (zero divisor gives 0, `%` takes the left sign), `MCSHL`, `MCSHR` (arithmetic, count 16 or more saturates), `MCAND`, `MCOR`, `MCXOR`, `MCNOT`, `MCBOOL`; verify with a hand-written `.asm` run in the shell that prints their results for `-7/2`, `-7%3`, `5/0`, `1<<4`, `-16>>2`.
- [x] 1.2 `crt.asm`: signed compare helpers (`MCLT`, `MCLE`, `MCEQ`, `MCNE`) leaving 0 or 1 in `MCAC`; verify the same way, including `-1 < 1`.

## 2. Lexer and parser

- [x] 2.1 `lex.c`: tokens `T_EQ`, `T_NE`, `T_LE`, `T_GE`, `T_ANDAND`, `T_OROR`, `T_SHL`, `T_SHR`; drop `if` and `else` from the unsupported list and add `T_IF` and `T_ELSE`; verify that `while` still reports `unsupported: while`.
- [x] 2.2 `gen.c`: emit the new operators and a label counter with `g_label`, `g_jump`, and `g_jumpfalse` (inverted branch plus `JMP`); verify with the generated text for `a < b` in a small program.
- [x] 2.3 `parse.c`: the precedence ladder `mul` through `lor`, `cond`, unary `!`, `~`, `+`, and `expr`; `&&`, `||` and `?:` use the labels; verify with the arithmetic, bitwise and comparison scenarios.
- [x] 2.4 `parse.c`: the `if`/`else` statement, `else if`, a stray `else` as `expected an expression`, and a missing `(` or `)` as the usual `expected` errors; verify with the `max`, chain and dangling-else scenarios.
- [x] 2.5 Check `mcc`'s size: build the image and confirm it fits below `$C800` with room for the stack; record the size in the ADR.

## 3. Tests and samples

- [x] 3.1 `examples/mcc/ops.c` and `examples/mcc/branch.c`: samples that print every operator's result and the `if`, `else if`, `?:` and short-circuit cases.
- [x] 3.2 `features/mini-c.feature`: scenarios for precedence, signed division and remainder, shifts and bit operators, division by zero, comparisons, logical results, skipped right sides, `?:`, `max`, `else if`, dangling else, and unsupported `while`; run `go test ./features` and see them pass.

## 4. Docs and checks

- [x] 4.1 ADR 0087, plus `docs/adr/README.md` and the AGENTS.md list; verify the index and list agree.
- [x] 4.2 `docs/mini-c.md` (operators, precedence, edge rules, `if`/`else`, new limits), `README.md` line, and the deck slides `examples` and `next` (what shipped and what comes next, ADR count on `glance`); render the slides to check they fit.
- [x] 4.3 Run `make test`, `make lint` and `make bdd`; compile and run both samples with `go65 -headless -root examples` and check the output.
