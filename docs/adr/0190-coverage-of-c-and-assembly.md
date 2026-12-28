# 190. Coverage of C and assembly

Date: 2026-12-27

## Status

Accepted

## Context

`examples/` has tests in its own languages ([ADR 0183](0183-tests-in-the-machine.md)), but nothing said which of its lines they run. `six -profile` already sees the processor before each instruction ([ADR 0176](0176-profile-and-pictures-at-ticks.md)). What was missing was the way from an address back to a line.

## Decision

- **`six -coverage file,file`** follows these programs and prints a table when the run ends. As for a profile, names and lines come from the sources, which are built again out of sight, so there is no file that could be out of date.
- **The host assembler keeps the place of each line** through includes and macros. What a macro gives belongs to the line that has its name.
- **`mcc -g` writes `;@12 name.c` before the code of a statement.** A comment changes no address, so the image that runs needs no `-g`. After a statement inside another one the outer one's line comes again: the jump back of a loop would else count for the last line of its body.
- **Lines count, and branches are listed.** A line has run if any of its instructions has. A conditional branch that only went one way is told by its line, which finds an `if` without its other case. The percentage is of lines only, as `mcc` also makes branches of its own.
- **Segments share addresses**, so the number of the one in the window is read from the variable of the C library. A program in assembly with overlays of its own has no such variable, and its segments show as never run.
- **All programs of a run are added up by file and line.** `make coverage` gives it all suites in one session.
- **No minimum.** Most of `rails`, `vi` and the shell is tested from Rust and `features/`, whose runs are not counted. So the numbers are low where the tests are good: 12% for `rails.c`. A gate would ask for tests in the wrong place. The lists are to be read when a suite is written.

Rejected: a file of symbols from `mcc` or `asm`, and marks as instructions, which change the program.

## Consequences

- All suites take 4 seconds, against less than one without, nearly all of it to compile the C sources again.
- Only code that is in one of the programs counts. The library gives a program what it uses ([ADR 0164](0164-programs-get-what-they-use.md)), so a function that no test calls is not in the table. The lines of the library are those of the packed files in `lib/mcc`.
- Code that is copied before it runs is not seen.
- The shell and other programs that come as images are not followed.
