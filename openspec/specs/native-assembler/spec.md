# native-assembler Specification

## Purpose

`asm` is a mini-C program that assembles 6502 source into a load image inside the machine, so a program can go from C to a runnable binary without any host tool.

## Requirements

### Requirement: as writes a load image beside the source
`asm path.asm`, run from the shell, MUST assemble `path.asm` and write the result to the same path with `.asm` removed, replacing any file there. The file MUST begin with the program's origin as two little-endian bytes (ADR 0066), followed by the assembled bytes from the origin to the highest byte written. `asm` MUST print nothing on success. With no argument, or a path that does not end in `.asm`, it MUST print a usage line and write nothing.

#### Scenario: Assemble hello
- **GIVEN** a root holding `hello.asm` that starts `* = $0A00` and ends in `RTS`
- **WHEN** the operator enters `asm hello.asm`
- **THEN** the file `hello` exists, its first two bytes are `00 0A`, and the shell runs it with `./hello`

#### Scenario: Wrong extension
- **WHEN** the operator enters `asm hello.c`
- **THEN** `asm` prints a usage line and writes no file

### Requirement: The image matches the host assembler
For any source without `GO`, the image `asm` writes MUST hold the same origin and bytes as the host assembler produces for the same source and includes, with no output byte differing. A source with `.overlay` sections MUST become the extended image (ADR 0108) with the same segments.

#### Scenario: Program written by mcc
- **GIVEN** the `.asm` that `mcc` wrote for each sample in `examples/`
- **WHEN** `asm` assembles it
- **THEN** the image equals the host assembler's bytes from origin to last byte

#### Scenario: Library with macros and includes
- **GIVEN** a source that includes `/lib/mcc/crt.asm` and uses its macros
- **WHEN** `asm` assembles it
- **THEN** the image equals the host assembler's

### Requirement: Accepted syntax
`asm` MUST accept every mnemonic and addressing mode the host assembler encodes, labels (with or without a following instruction), `name = value`, `* = value` and `.org value`, `.byte` lists, `.text "string"`, values written as decimal, `$hex`, a label or name, `<value`, `>value` and `value+offset`, `.macro` definitions with parameters, and `.include "path"`. A forward reference to a label MUST resolve. A zero-page operand MUST use the zero-page encoding exactly where the host assembler does.

#### Scenario: Forward branch and low/high bytes
- **GIVEN** `BNE done`, `LDA #<table`, `LDA #>table`, `done:` and `table:` defined after use
- **WHEN** `asm` assembles the file
- **THEN** the branch offset and the two immediates are the values the host assembler writes

#### Scenario: Root-absolute include
- **GIVEN** a source with `.include "/lib/mcc/stdio.asm"`
- **WHEN** `asm` assembles it
- **THEN** the file is read from `/lib/mcc/stdio.asm` and its lines are assembled in place

### Requirement: Errors name the line and write nothing
On the first error `asm` MUST print `file:line: message` (the included file's own name and line when the error is in an include), remove its temporary file, and leave any existing output unchanged. Messages MUST cover an unknown mnemonic, an undefined label, a branch out of range, an unreadable or cyclic include, and a value that does not fit its operand.

#### Scenario: Undefined label
- **GIVEN** `bad.asm` whose third line is `JMP nowhere`
- **WHEN** the operator enters `asm bad.asm`
- **THEN** `asm` prints `bad.asm:3: undefined label: nowhere`
- **AND** the file `bad` is not created or changed

#### Scenario: An overlay without a slot
- **GIVEN** a source with `.overlay 32`
- **WHEN** `asm` assembles it
- **THEN** `asm` prints `file:line: an overlay is 0 to 31: .overlay 32` and writes nothing

#### Scenario: Main bytes in the window
- **GIVEN** a source with an overlay whose main bytes go past `$7800`
- **WHEN** `asm` assembles it
- **THEN** `asm` says that the program passes the overlay window and writes nothing

### Requirement: Native build replaces the host assembler for a command
After `asm bin/name.asm` writes `bin/name`, entering `name` at the shell MUST run that image instead of assembling `bin/name.asm`.

#### Scenario: cpp without the host assembler
- **GIVEN** `bin/cpp.asm` written by `mcc`
- **WHEN** the operator enters `asm bin/cpp.asm` and then `cpp bin/cpp.c`
- **THEN** the second command runs the image from `bin/cpp`

### Requirement: asm writes to -o when given
`asm -o out path.asm` MUST write the load image to `out` instead of the path with `.asm` removed, through `out.tmp` and a rename on success as before. Without `-o` the output path MUST be unchanged. A `-o` without a path, or any other extra argument, MUST print `usage: asm [-d] [-o out] file.asm` and write nothing.

#### Scenario: Write the image elsewhere
- **WHEN** the operator enters `asm -o hello.img hello.asm`
- **THEN** `hello.img` holds the image and no file `hello` is written

### Requirement: Character literals match the host assembler
`asm` MUST accept the same `'c'` literals as the host assembler, with the same values, the same handling of a quoted `;`, and the same rejection of malformed ones, and the image MUST stay byte for byte equal to the host's.

#### Scenario: Same image with literals
- **GIVEN** a source using `LDA #'H'`, `CMP #';'`, `LDX #'"'` and `.byte 'a','z'`
- **WHEN** `asm` assembles it
- **THEN** the image equals the host assembler's bytes

#### Scenario: Malformed literal
- **GIVEN** `LDA #'HI'`
- **WHEN** `asm` assembles it
- **THEN** it prints `file:line: message` and writes no image

### Requirement: asm writes up to 32 segments
`asm` MUST accept `.overlay 0` to `.overlay 31` and write the same extended image as the host assembler. It MUST leave no temporary segment file behind, on success or failure.

#### Scenario: First and last file segment
- **GIVEN** a source with `.overlay 6` and `.overlay 31` sections
- **WHEN** `asm` assembles it
- **THEN** the image equals the one the host builds
- **AND** the directory holds only the source and the image

### Requirement: Random lines match the host assembler
The tests MUST give `asm` and the host assembler the same random source from a fixed seed, with every legal opcode, and the images MUST be equal.

#### Scenario: A fixed seed
- **WHEN** the tests run
- **THEN** both images have the same origin and bytes

### Requirement: Lines that nothing uses are left out
Both assemblers MUST accept `.need` with one or more names. The lines that follow, up to the next `.need` or `.endneed`, MUST be part of the program only when the operand of an instruction other than a branch, or a `.byte`, above the line uses one of the names, and that name has no definition above. A line that is left out MUST define nothing. Both assemblers MUST decide the same.

#### Scenario: A routine that is called
- **GIVEN** `JSR first`, then `.need first` with the routine `first`, then `.need other` with the routine `other`
- **WHEN** `asm` assembles it
- **THEN** the image has `first` and not `other`

#### Scenario: A use that comes too late
- **GIVEN** `.need a` with the routine `a`, and `JSR a` below it
- **WHEN** the source is assembled
- **THEN** the error is `undefined label: a`

### Requirement: Both assemblers refuse the same lines
`asm` MUST refuse a line exactly when the host assembler does, and with the same message behind its `file:line:`. Only `GO`, and the limits on the length of lines and names and on the number of macros, are different.

#### Scenario: Odd lines
- **GIVEN** 400 lines from a fixed seed, with modes that do not exist, values that do not fit and malformed directives
- **WHEN** both assemblers get each of them
- **THEN** both refuse it for the same reason, or both write the same bytes

#### Scenario: A branch that grows, without a target
- **GIVEN** a source whose third line is only `JNE`
- **WHEN** `asm bad.asm` assembles it
- **THEN** it prints `bad.asm:3: missing value`

### Requirement: -d lists what asm reads
`asm -d dir/name.asm` MUST also write `dir/.name.d`: the files that the source includes, at any depth, a name on each line and before the file is opened, and a line with a dot at the end. A name MUST start at `dir`, or with a slash. A run that fails MUST leave the list without the dot. Without `-d` it MUST NOT write a list.

#### Scenario: An include and what it includes
- **GIVEN** `src/p.asm`, which includes `../lib/one.asm`, which includes `two.asm`
- **WHEN** the operator enters `asm -d src/p.asm`
- **THEN** `src/.p.d` has `../lib/one.asm`, `../lib/two.asm` and a dot

### Requirement: Names keep their length as on the host
`asm` MUST write the long form for the same addresses as the host assembler, and MUST refuse a name with two different values with the same message.

#### Scenario: Odd lines with a name below
- **GIVEN** odd lines that use a zero-page constant from the end of the source
- **WHEN** both assemblers get each of them
- **THEN** both refuse it for the same reason, or both write the same bytes

### Requirement: Branches grow as on the host
`asm` MUST make the same branches long as the host assembler. It MAY refuse a source with over 4,096 of them, or with over 128 labels between branches that wait for theirs.

#### Scenario: Random lines
- **GIVEN** random lines with branches of up to 88 lines in both directions
- **WHEN** both assemblers get them
- **THEN** the images are equal

### Requirement: Names of values
In `asm`, the name in `name = value` MAY have any length, and the name of an instruction there MUST be an error.

#### Scenario: The name of an instruction
- **WHEN** `asm` assembles a source with `LDA = 5`
- **THEN** it reports an error
