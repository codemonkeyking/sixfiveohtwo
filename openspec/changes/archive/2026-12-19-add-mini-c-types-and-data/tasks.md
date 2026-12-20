# Tasks

## 1. Foundations

- [x] 1.1 Check the assembler: a `.byte <label, >label` data line and a label arithmetic constant (`G_x = MCEND+4`) assemble; if `<`/`>` fail in data, add a two-byte `.word` directive to `internal/assemble` with a unit test; run a hand-written `.asm` that proves it.
- [x] 1.2 `examples/src/mcc/types.c`: the type table (kinds, sizes, signedness, pointer and array interning, struct and union members, 64 types) and `sizeof`; replace `etype`, `vtype`, `pointee` and the `TY_*` arithmetic with handles; check every existing mini-C scenario still passes.
- [x] 1.3 `examples/src/mcc/const.c`: the constant-expression evaluator over 32-bit integers; use it for `case` labels first; check `case 2 * 3:` and `case 'a':`.
- [x] 1.4 Frame offsets in bytes: a local's size comes from its type, `FS_name` totals them, aggregates round up to even; check an existing sample with a `char` local and a pointer local.

## 2. Types and conversions

- [x] 2.1 `lex.c`, `parse.c`: type keywords `unsigned`, `signed`, `short`, `long` (and `long long` as `unsupported: long long`), `const`, `volatile`, `register`, `auto`, plus `float` and `double` as unsupported; `signed char` and `unsigned` declare and load correctly; check `signed char c = 200`.
- [x] 2.2 `crt.asm`: unsigned `MCUDIV`, `MCUMOD`, `MCUSHR`; usual conversions pick them and the unsigned compares; check `u / 2`, `u > 1`, `u >> 15` for `65535`.
- [x] 2.3 `crt.asm`: `MCHI` and the long helpers (add, subtract, multiply, divide, remainder, shifts, bitwise, compares, negate, widen and narrow), 4-byte push and frame slots, long constants; check `a * b`, `a / b`, `a % b` for `100000` and `3`.
- [x] 2.4 `parse.c`: casts `(type)e` and the cast-versus-parenthesis test; `typedef` names as type starts; check `(char)300`, `(unsigned)-1`, `(long)-1 > 0`.
- [x] 2.5 `stdio.asm`: `%u`, `%x`, `%ld`, `%lu`, `%lx`; check each against known values.

## 3. Aggregates and data

- [x] 3.1 Arrays: declarators with constant sizes and `[]`, decay to pointers, `sizeof`, array parameters, local and global; check the sum and two-dimensional samples.
- [x] 3.2 Globals: `G_name` labels, initialized data after the strings, the `MCEND` and `MCBSS` scheme and zeroing at start, the `$C800` check; check a global and a re-run.
- [x] 3.3 Initializers: brace lists, string initializers, constant addresses in data, and local initializer lists; check `int primes[] = {2, 3, 5}` and `int* p = &v`.
- [x] 3.4 `struct` and `union`: tags, members, `.` and `->`, `MCCOPY` struct assignment, brace initializers, by-value arguments rejected; check the point, union and linked-list samples.
- [x] 3.5 `enum` and `typedef`; enum constants in the constant evaluator, `case` labels and array sizes.
- [x] 3.6 `static` and `extern`: file scope names, persistent locals with mangled labels, undefined `extern` reported; check `next()`.
- [x] 3.7 `goto` and labels: the statement-start lookahead, per-function labels, undefined and duplicate label errors; check the count-to-three sample.

## 4. Samples, tests, and size

- [x] 4.1 `examples/mcc/types.c`, `data.c`, `structs.c` and `goto.c`: samples with one output line per rule.
- [x] 4.2 `features/mini-c.feature`: scenarios for every requirement above, including each error, plus a re-run scenario for globals; run `go test ./features` and see them pass.
- [x] 4.3 Compile and run every file in `examples/mcc/` and the C-in-C check from the existing scenarios; confirm `hello.asm` still runs and its size growth is recorded.
- [x] 4.4 Measure the cc65 image of `mcc` against `$0800`–`$C800`; if it does not fit with room for the soft stack and `FILE` buffers, split the compiler into passes before continuing and record the split in the ADR.

## 5. Docs and checks

- [x] 5.1 ADR 0089, plus `docs/adr/README.md` and the AGENTS.md list.
- [x] 5.2 `docs/mini-c.md`, the README line, and the deck slides `examples`, `next` and `glance` (ADR count); render the slides to check they fit.
- [x] 5.3 Run `make test`, `make lint` and `make bdd`.
