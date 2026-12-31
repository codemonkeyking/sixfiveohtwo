# mini-c-targets Specification

## Purpose

Define the intermediate form between the two halves of the mini-C compiler, the processors that it writes code for, and what each half may know of the other's work.

## Requirements

### Requirement: The compiler can stop at the intermediate form
`mcc -i path.c` MUST write the intermediate form to the same path with the extension `.ir`, and no assembly. Without `-i`, no `.ir` file MUST be left, whether the compile succeeds or fails.

#### Scenario: Only the form
- **WHEN** the operator enters `mcc -i hello.c`
- **THEN** `hello.ir` exists and `hello.asm` does not

#### Scenario: A whole compile
- **WHEN** the operator enters `mcc hello.c`
- **THEN** `hello.asm` exists and `hello.ir` does not

### Requirement: Both halves are one command
`mcc` MUST start the second half itself, and what follows it on the line, in a script or in the shell's queue MUST find the assembly finished. The exit status MUST be that of the half that ended last.

#### Scenario: The next command on the line
- **WHEN** the operator enters `mcc hello.c && asm hello.asm`
- **THEN** `asm` assembles the new `hello.asm`

#### Scenario: An error in the second half
- **GIVEN** a function that is too large for an overlay
- **WHEN** the operator enters `mcc -overlay big.c`
- **THEN** the error names the file, the line and the function, `$?` is 1, and an old `big.asm` is unchanged

### Requirement: A missing second half is an error
When the second half cannot be loaded, `mcc` MUST say which file is missing, end with a nonzero status, and leave an old `.asm` file as it was.

#### Scenario: No mcg65
- **GIVEN** a root without `/bin/mcg65`
- **WHEN** the operator enters `mcc hello.c`
- **THEN** the screen shows `mcc: cannot start /bin/mcg65`

### Requirement: The second half refuses a form it does not know
The intermediate form MUST begin with its version and the sizes it was written for. The second half MUST refuse a file with another beginning, or one that is cut off, and write no assembly.

#### Scenario: A file that is cut off
- **WHEN** `mcg65` reads an `.ir` file without its last byte
- **THEN** it reports `not a whole intermediate form` and writes no assembly

### Requirement: The form names no processor
The intermediate form MUST NOT hold instructions, registers, helper names, frame offsets or an order of bytes. It MUST give the width and sign of every operation, and tell pointers from integers.

#### Scenario: One form for two processors
- **WHEN** a program is compiled with and without `-65c02`, each with `-i`
- **THEN** both `.ir` files are the same, byte for byte

#### Scenario: A constant of two bytes
- **WHEN** a global `int` gets the value 258
- **THEN** the form says 258 and its width, not two bytes in an order

### Requirement: Sizes come from one place
The first half MUST take the sizes of `int` and of pointers and the alignment of members from one table. A test MUST build it with pointers of 4 bytes and members at even addresses, and find `sizeof`, the offsets of members and the steps of pointers right for these.

#### Scenario: A pointer of four bytes
- **GIVEN** a first half built with these sizes
- **WHEN** it compiles a `struct` of a `char` and a pointer
- **THEN** the pointer is at offset 2 and the `struct` has 6 bytes

### Requirement: Code for the 65C02 on request
With `-65c02`, `mcc` MUST write assembly that may use the instructions of the 65C02. Without it, the assembly MUST only use those of the NMOS 6502.

#### Scenario: Zero in memory
- **WHEN** `mcc -65c02` compiles the store of 0 to a global `char`
- **THEN** the assembly has `STZ` for it, and without the option it does not

#### Scenario: The same results
- **WHEN** each benchmark of `examples/mcc/bench` runs on a 65C02 with this code
- **THEN** it gives the result that it gives on the 6502

### Requirement: Code for the 65C02 is as good as rewritten code
For each benchmark, with and without `register`, the code that `mcc -65c02` writes, with the library rewritten as before, MUST take no more cycles and no more bytes on a 65C02 than the rewritten 6502 code that was recorded before.

#### Scenario: The recorded numbers
- **WHEN** the numbers of the 65C02 are measured
- **THEN** none is above the one recorded before this change

### Requirement: Compiling stays fast
Both halves together MUST take at most 10% more cycles for `examples/bin/xmas.c` than `mcc` took as one program. A test MUST hold the number.

#### Scenario: The largest source of the tests
- **WHEN** `xmas.c` is compiled
- **THEN** the cycles from the start of `mcc` to the end of `mcg65` are within the limit
