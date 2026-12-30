# Spec Delta

## ADDED Requirements

### Requirement: Register variables
A `char`, `int`, `unsigned` or pointer that a function declares `register`, as a local or a parameter, MUST be kept in zero page while there is room for it, which is for eight at once. One more, or one of another type, MUST work as a variable without the word.

#### Scenario: A counter
- **WHEN** `register int i;` counts a loop
- **THEN** the loop's code uses the variable in zero page, without the frame

#### Scenario: Nine of them
- **WHEN** a function declares nine `register int` variables, gives each a value and prints their sum
- **THEN** the sum is right

#### Scenario: A register parameter
- **WHEN** a function with `register char* p` walks a string and returns its length
- **THEN** the length is right, and the caller's pointer is unchanged

### Requirement: Register variables survive calls
A call MUST leave the `register` variables of its caller as they were, also when the function calls itself, is called through a pointer, is in another segment, or is an interrupt handler of `<irq.h>`.

#### Scenario: Recursion
- **WHEN** a recursive function keeps its argument in a `register` variable and uses it after the call of itself
- **THEN** the result is the same as without `register`

#### Scenario: Across segments
- **WHEN** a program with `register` variables is built with `-overlay` and calls between segments
- **THEN** it prints what it prints without `-overlay`

#### Scenario: Under interrupts
- **WHEN** the timer calls a handler with `register` variables while the program loops with its own
- **THEN** the program prints the same sum as without the handler

### Requirement: A register variable has no address
`&` on a variable declared `register` MUST be an error that names it.

#### Scenario: The address of a register variable
- **WHEN** `register int r; f(&r);` is compiled
- **THEN** `mcc` reports `address of register variable: r` with the file and line

### Requirement: Bytes are worked on in place
For `+`, `-`, `&`, `|` and `^` of two operands that are each an unsigned byte variable or a constant below 256, `mcc` MUST write the instructions in place, without a call. The result MUST be that of `int` arithmetic when it is used as an `int`.

#### Scenario: A sum that is stored in a byte
- **WHEN** `c = a + b;` is compiled for three `unsigned char` variables
- **THEN** the statement has no `JSR`

#### Scenario: A sum above a byte
- **WHEN** `n = a + b;` runs with `unsigned char` values 200 and 100 and an `int n`
- **THEN** `n` is 300

#### Scenario: A difference below zero
- **WHEN** `n = a - b;` runs with `unsigned char` values 1 and 2 and an `int n`
- **THEN** `n` is -1

### Requirement: A test of bytes branches on a compare
A test that compares an unsigned byte variable with another, or with a constant below 256, MUST be a load, at most one `CMP`, and branches, without a call. The same comparison used as a value MUST be 0 or 1.

#### Scenario: A loop to a constant
- **WHEN** `while (c < 200)` is compiled for an `unsigned char c`
- **THEN** the test has a `CMP` and no `JSR`

#### Scenario: The value of a comparison
- **WHEN** `n = c < 200;` runs with `c` 199, and then 200
- **THEN** `n` is 1, and then 0

### Requirement: A test of a register word is written in place
A test that compares a `register` variable of two bytes with a constant or another `register` variable MUST have no call, and MUST be right for the whole range of its type, signed or unsigned.

#### Scenario: Signed limits
- **WHEN** `register int i` is -32768 and is compared with 1 by `<`
- **THEN** the test is true

#### Scenario: Unsigned limits
- **WHEN** `register unsigned u` is 65535 and is compared with 1 by `<`
- **THEN** the test is false

### Requirement: Increments happen in place
`++`, `--`, `+= 1` and `-= 1` on a global or `register` variable of one or two bytes MUST be an `INC` or `DEC` of the variable when the statement does not use the value. When the value is used, it MUST be the old one behind the variable and the new one before it.

#### Scenario: Carry into the high byte
- **WHEN** `++n;` runs for a global `int n` of 255, and then `--n;`
- **THEN** `n` is 256, and then 255

#### Scenario: Both values
- **WHEN** `a = i++; b = ++i;` runs with `i` 5
- **THEN** `a` is 5 and `b` is 7

### Requirement: A byte indexes an array directly
An element of a global array of at most 256 bytes, with elements of 1 or 2 bytes and an `unsigned char` variable as its index, MUST be read and written with an indexed instruction. So MUST a byte behind a `register` pointer.

#### Scenario: A table of bytes
- **WHEN** `s += t[i];` is compiled for `unsigned char` `s`, `i` and `t[200]`
- **THEN** the element is read with `,Y` and the statement has no `JSR`

#### Scenario: A table of words
- **WHEN** `t[i]` is written and read back for `int t[128]` with `i` 0 and 127
- **THEN** both elements have their values and the ones beside them are unchanged

### Requirement: Fast loops
The samples of `examples/mcc/speed.c` MUST stay within these cycles: the sieve of 1,024 flags with `register` variables 450,000, the sum of 200 bytes with them 12,000, and the same sum without them 41,000.

#### Scenario: The limits hold
- **WHEN** `speed.c` is compiled and each of its functions is timed
- **THEN** each has the right result and takes no more than its limit

### Requirement: Benchmarks of speed and size
Each program of `examples/mcc/bench` MUST have its cycles and the bytes of its image recorded, with and without `register`. A build in which one of these numbers is more than 2% above the recorded one MUST fail the tests.

#### Scenario: A program gets slower or larger
- **WHEN** a change of `mcc` makes a benchmark take 3% more cycles or bytes
- **THEN** the test names the program and both numbers

### Requirement: Faster code is not larger
The image of an existing program MUST NOT be larger than before this requirement when its source is unchanged.

#### Scenario: The largest programs
- **WHEN** `chess`, `lunar`, `rails`, `sudoku` and `xmas` are built
- **THEN** none is larger than the size recorded for it before the change

## MODIFIED Requirements

### Requirement: Generated programs keep to the C memory map
A generated program MUST load at `$0A00`. Its runtime MUST use only zero page `$C0`–`$FF`, `$60`–`$6F` for `register` variables, and a stack below `$D000` (ADR 0071, 0203), and MUST NOT write the OS slots `$A0`–`$AF` except through syscalls and for the exit status.

#### Scenario: Shell state survives a program
- **GIVEN** a compiled hello
- **WHEN** it runs twice in a row
- **THEN** both runs print `hello, world` and the prompt shows the same directory

#### Scenario: Zero page of the output
- **WHEN** a program without `register` variables is compiled
- **THEN** its own code writes no zero page below `$C0`

### Requirement: Generated code uses fused helpers
mcc MUST emit at most one runtime helper call for pushing a constant, loading a local, reading a member through a local pointer, and applying a binary operator to a byte constant, and MUST work out operators on two constants itself. A program compiled this way MUST print what it printed before.

#### Scenario: A smaller image with the same output
- **GIVEN** a root with the mini-C compiler and the sample `examples/mcc/ops.c`
- **WHEN** the operator compiles and runs `ops.c`
- **THEN** the output is unchanged
- **AND** each line is the same whether its operands are constants or not

### Requirement: Storage-class and qualifier keywords, and goto
mcc MUST accept `const`, `volatile` and `auto` and ignore them, MUST accept `register`, and MUST accept `goto name;` and `name:` labels within a function. A label MUST be visible in the whole function it is in, a `goto` to a label never defined MUST be an error when the function ends, and a label defined twice MUST be an error.

#### Scenario: Qualifiers are ignored
- **GIVEN** `const int k = 4; volatile int v = 2; register int r = k + v;`
- **WHEN** `main` prints `r` with `%d`
- **THEN** the screen shows `6`

#### Scenario: goto forward and back
- **GIVEN** a function that counts to 3 with a `goto` back to a label, then jumps forward past a `puts("skipped")`
- **WHEN** it runs
- **THEN** the count is 3 and `skipped` does not print

#### Scenario: A label that is never defined
- **GIVEN** a function with `goto nowhere;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: undefined label: nowhere`
