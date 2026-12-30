# Tasks

Each group: the test first, seen to fail; then the code, `make tools`, and the tests of `crates/examples` green.

## 1. Measures and safety net

- [x] 1.1 Record the image sizes of `chess`, `lunar`, `rails`, `sudoku` and `xmas` in a test that fails when one grows; verify that it passes now and fails with a size one byte smaller
- [x] 1.2 Add `examples/mcc/speed.c` (sieve, byte sum with and without `register`) and a test of results and cycles; verify that the results are right and the limits fail
- [x] 1.3 Extend the random programs of `whole.rs` with `register` locals and parameters, unsigned byte arithmetic used as byte and as `int`, comparisons as values, `++`/`--` before and behind, and byte indexes into arrays of 1 and 2 bytes; verify that today's `mcc` passes
- [x] 1.4 Add the benchmarks of `examples/mcc/bench` (calls, crc, matrix, queens, records, sieve, sort, strings), with `REGISTER` in place of `register`, and a test that prints cycles and bytes; keep the numbers of today's `mcc` for the ADR

## 2. Bytes in A

- [x] 2.1 Add cases to `short.rs` for `c = a + b`, `-`, `&`, `|`, `^` without `JSR`, and running cases for 200 + 100 and 1 - 2 as `int`; see them fail or pass as expected
- [x] 2.2 Add the pending byte in A with its high byte (0, carry, borrow) to `gen.c`, its helpers to `crt.asm`, and byte stores from A; verify with 2.1, `whole.rs` and 1.1

## 3. Tests on flags

- [x] 3.1 Add cases for `==`, `!=`, `<`, `<=`, `>`, `>=` of bytes in a test (a `CMP`, no `JSR`) and as a value, with the constants 0 and 255; see the first kind fail
- [x] 3.2 Add the pending condition, and use it in `g_skip`, `!`, `&&` and `||`; verify with 3.1, `whole.rs` and 1.1

## 4. Increments and indexing

- [x] 4.1 Test and write `INC`/`DEC` for global variables, with the old and the new value when used; verify 255 to 256 and back, and that a constant address keeps its load and store
- [x] 4.2 Test and write indexed loads and stores for global arrays with a byte index, 1 and 2 bytes each; verify elements 0, 127 and 255 and their neighbors, and the limit of 41,000 cycles in `speed.c`

## 5. Register variables

- [x] 5.1 Test and write the slots in `lex.c`, `sym.c` and `parse.c`: types, eight at once, reuse after a block, and `address of register variable: r`; verify the nine-variable case
- [x] 5.2 Test and write saving and restoring by way of `EN_name` and `E_name`, and `register` parameters; verify recursion, a call through a pointer, `-overlay` and an `irq_every` handler
- [x] 5.3 Test and write code in place for `register` words: load, store, `+`, `-`, comparisons over the whole range signed and unsigned, `INC`/`DEC`, and `*p`, `p[i]`, `p->m` with `(reg),Y`; verify with `whole.rs` and all limits of `speed.c`
- [x] 5.4 Write the ADR (next number, index updated) and update `docs/memory-map.md` (`$60`–`$6F`), `docs/hardware.md` and its slides if they list zero page, and `docs/mini-c.md` ("How the output works", "Fast code", "Assembly of your own"); verify that the examples in the text compile

## 6. Debugger

- [x] 6.1 Test and write the `;@r` note and `RS_name` in `mcc -g`; verify that the image is the same with and without `-g`
- [x] 6.2 Test and write reading them in `crates/debug`, in the function that is stopped and in a caller, and through `crates/dap`; verify with a program whose two nested functions both have `register` variables, and document the note in `docs/mini-c.md`

## 7. Faster tools

- [x] 7.1 Profile `cpp`, `mcc` and `asm` building `xmas.c`, and note their cycles before
- [x] 7.2 Use `register` in their busiest functions and keep it only where the cycles fall; verify with 7.1 again, and put the measured numbers in the ADR and `docs/mini-c.md`

## 8. Integration

- [x] 8.1 Run `make tools` twice; verify that the second run changes no byte
- [x] 8.2 Update the slides that the change touches (`glance` and `next`; `kernal` and the hardware slides do not list zero page), and republish the deck; verify the published slides
- [x] 8.3 Record the numbers of the benchmarks in the test, and before and after in `docs/mini-c.md` and the ADR
- [x] 8.4 Run `make check` and `make c-testsuite`; verify that all pass, with no new line in `c-testsuite.skip`
