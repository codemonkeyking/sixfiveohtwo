# Tasks

Each task writes its failing test before the code (AGENTS.md). After a task that changes a tool or the library, run `make tools` and commit the images with the sources.

## 1. Ground

- [x] 1.1 Add a test tool that builds every example and benchmark and keeps the images under `target/`, then compares; it passes on the present compiler and fails, with the program's name, after a change to one helper call
- [x] 1.2 Add `six_chain` to `sixsys.asm` and `sixsys.h`; tests: a program starts another with arguments, plain and with segments; the status is that of the second; `a && b` waits for it; a missing file returns an error to the caller
- [x] 1.3 Record the cycles that `mcc` takes for `xmas.c` and `hello.c` today in a test, and count the operations that `parse.c` asks for on `xmas.c`; estimate the time of the file from both and write it into the design. If the estimate is above the 10%, stop and ask the user

## 2. The border inside one program

- [x] 2.1 Fold constants in the first half, with its own held constant, and stop reading `pend` in `parse.c`; the images are the same
- [x] 2.2 Replace helper names, `h`-values and `outf` in `parse.c`, `const.c` and `sym.c` by operations as in the design's table; `grep` finds no `MC…` name, `pnd` or `outf` there, and the images are the same
- [x] 2.3 Move frame offsets, registers, the `;@` comments of variables, segments and `finish` behind the border; the tests of `-g`, `registers.rs`, `paged.rs` and the debugger pass, and the images are the same
- [x] 2.4 Refuse `&` on every variable declared `register`, also a ninth one; a test finds `address of register variable: r`
- [x] 2.5 Put the sizes and the alignment into `sizes.c` and use them where the design lists an assumption; the images are the same

## 3. Two programs

- [x] 3.1 Write `ir.c` with the operations, their shapes, the writer and the reader, and the tool that prints an `.ir` file; tests write and read each operation, and refuse another version and a file that is cut off
- [x] 3.2 Make `mcg65.c` from the second half and let `mcc` write the file and start it, with `-i`; the scenarios of `mini-c-targets` for `-i`, the command line, errors and a missing half pass, and the images are the same
- [x] 3.3 Add `mcg65` to the lists of tools in `crates/{cc,osfs,bundle,examples,features,testroot}`, `scripts/gates.sh` where needed, and `make tools`; all seven build themselves to the same bytes
- [x] 3.4 Hold the cycles of `mcc` with `mcg65` for `xmas.c` to 110% of 1.3; if they are above, order the functions and segments, then stop and ask the user
- [x] 3.5 Test that the form is free of the processor: build the first half with 4-byte pointers and even addresses, and check `sizeof`, offsets, steps of pointers and data in the printed form
- [x] 3.6 Write the ADR (next free number; the form, the file, two programs, `six_chain`), its line in the index, and "Superseded in part" where ADR 0203 says one pass; describe both halves, `-i` and the limits in `docs/mini-c.md`, `docs/c.md` and `AGENTS.md`; the commands in the text run as written
- [x] 3.7 Remove the comparison of 1.1; `make check` passes

## 4. The 65C02

- [x] 4.1 Hand `-65c02` from `mcc` to `mcg65` and write the instructions of the design; a test for each, one that the plain output has none of them, and one that both `.ir` files are the same
- [x] 4.2 Add `-65c02` to `cc`, with `-S` only; tests of the usage error and of the assembly
- [x] 4.3 Let `crates/compare` take this code and rewrite only the library; all results agree, no number of the 65C02 is above the recorded one, and `make compare WRITE=1` records the new ones
- [x] 4.4 Say in `docs/processors.md` what changed for the 65C02 and why, and in `docs/mini-c.md` how to get the code; `make compare` passes

## 5. The plan for the 68000

- [x] 5.1 Write `docs/mcc-68000.md`: what each operation of the form becomes, how the tree of an expression gives registers, the calling convention, the library, the assembler to use, how `crates/compare` would run it beside `gcc`, and the size of the work; every operation of `ir.c` is in its table, which a test checks
- [x] 5.2 Add the 68000 to `docs/backlog.md` as an item that names this plan

## 6. Together

- [x] 6.1 Update the slides `glance` (number of ADRs), `next` and `examples`, and publish them; the published slides show the change
- [x] 6.2 `make check`, `make c-testsuite` and `make compare` pass
