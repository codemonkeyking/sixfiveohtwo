# cc-driver Specification

## Purpose

`cc` is the compiler driver of the machine: it runs the preprocessor, compiler and assembler on one source file so a C or assembly source becomes a load image without a host tool.

## Requirements

### Requirement: cc runs the stages the input needs
`cc file.c` MUST queue `cpp`, then `mcc`, then `asm`, so the shell runs them in order after `cc` returns, and the result MUST be a load image (ADR 0066) at the `-o` path, or `a.out` in the current directory. `cc file.asm` MUST queue `asm` only. Any other extension MUST print a usage line, exit nonzero and write nothing.

#### Scenario: Compile a C file
- **GIVEN** a root holding `hi.c` and the `cpp`, `mcc` and `asm` images in `/bin`
- **WHEN** the operator enters `cc -o hi.img hi.c`
- **THEN** `.hi.i`, `.hi.asm` and `hi.img` exist and `./hi.img` runs the program

#### Scenario: Default output name
- **WHEN** the operator enters `cc hi.c`
- **THEN** the image is `a.out`

### Requirement: -E and -S stop early
`-E` MUST stop after preprocessing and `-S` after compiling to assembly. The result MUST go to the `-o` path, or to `name.i` or `name.asm` beside the source. `-E` and `-S` with an `.asm` input MUST be a usage error.

#### Scenario: Compile to assembly only
- **WHEN** the operator enters `cc -S hi.c`
- **THEN** `hi.asm` exists and no image is written

### Requirement: -u skips stages that are up to date
With `-u`, a stage MUST be skipped when its output exists and is not older than its input. Without `-u` every stage MUST run. A stage that reads the source MUST also run when a file that the source includes, at any depth, is newer than its output or missing, or when it did not come to its end the last time.

#### Scenario: Nothing changed
- **GIVEN** `hi.img` is newer than `hi.c`, `hi.i` and `hi.asm`
- **WHEN** the operator enters `cc -u -o hi.img hi.c`
- **THEN** no stage runs

#### Scenario: An edited header
- **GIVEN** a program that is built, whose `one.h` includes `two.h`
- **WHEN** `two.h` changes and the operator enters `cc -u -o hi.img hi.c`
- **THEN** all stages run

#### Scenario: A header with a mistake
- **GIVEN** a header with `#error no`
- **WHEN** the operator builds the program twice
- **THEN** both builds show the error

### Requirement: A failed stage stops the line
A queued stage that fails MUST leave its output unchanged and set a nonzero exit status, so the lines queued after it do not run. A usage error MUST make `cc` itself exit nonzero. `GO` in the source MUST report `unsupported: GO` from `asm`.

#### Scenario: Compile error
- **GIVEN** `bad.c` has a syntax error
- **WHEN** the operator enters `cc bad.c`
- **THEN** the compiler's error is shown and the exit status is nonzero

### Requirement: -overlay splits a large program
`cc -overlay file.c` MUST compile with `mcc -overlay`, and the image MUST hold the segments and run.

#### Scenario: The compiler builds itself
- **GIVEN** a root with the source of `mcc`
- **WHEN** the operator enters `cc -overlay -o /bin/mcc2 bin/mcc.c` and compiles a program with `mcc2`
- **THEN** the output is the same as that of `mcc`

### Requirement: -paged keeps the segments in the file
`cc -paged file.c` MUST compile with `mcc -paged`, and the image MUST hold the segments and run. `-paged` together with `-overlay` MUST print the usage line and build nothing.

#### Scenario: Build and run
- **GIVEN** a root with `many.c`
- **WHEN** the operator enters `cc -paged -o /bin/many many.c` and then `many`
- **THEN** the shell shows `sum 11175`

#### Scenario: Both options
- **WHEN** the operator enters `cc -paged -overlay many.c`
- **THEN** the usage line is shown and there is no `a.out`

### Requirement: cc builds carols
`cc -o carols.img carols.c` MUST build `examples/bin/carols.c` inside the machine. The program MUST play the notes of its songs, each on its timer tick, and MUST quit on a key.

#### Scenario: The notes are known
- **GIVEN** the time of day that a test sets
- **WHEN** the first song plays
- **THEN** the periods and gates stored for each voice are the recorded ones on every tick

### Requirement: cc shows how far a build is
Each stage that `cc` or `run` starts MUST show its place among those that run, its name and that of the source, a dot for every so many lines that it reads, and at the end the lines read or the bytes of the program. This MUST go to the screen and not into a file. An error or warning MUST start on a line of its own. With `cc -q` only errors and warnings MUST be shown.

#### Scenario: A C program
- **WHEN** the operator enters `cc -o hi src/hi.c`
- **THEN** `1/3 cpp hi.c 2 lines`, `2/3 mcc hi.c` and `3/3 asm hi.c` appear, each on its line

#### Scenario: A mistake
- **WHEN** `mcc` finds an error in `bad.c`
- **THEN** the line after `2/3 mcc bad.c` is the error

#### Scenario: Quiet
- **WHEN** the operator enters `cc -q -o hi src/hi.c`
- **THEN** the next line is the prompt

### Requirement: cc leaves its intermediate files
A full build MUST keep its intermediate files beside the source as `.name.i` and `.name.asm`, so it never overwrites a `name.asm` written by hand; `-E` and `-S` MUST leave `name.i` and `name.asm`. The files MUST be left in place.

#### Scenario: A file written by hand is safe
- **GIVEN** a root holding `hi.c` and a `hi.asm` written by hand
- **WHEN** the operator enters `cc hi.c`
- **THEN** `hi.asm` is unchanged
- **AND** `.hi.i` and `.hi.asm` exist

### Requirement: -65c02 writes assembly for the 65C02
`cc -S -65c02 file.c` MUST leave assembly for the 65C02. Without `-S`, `-65c02` MUST be a usage error that writes nothing, because `asm` and the machine have no 65C02.

#### Scenario: Assembly only
- **WHEN** the operator enters `cc -S -65c02 hi.c`
- **THEN** `hi.asm` is what `mcc -65c02` writes

#### Scenario: A whole build
- **WHEN** the operator enters `cc -65c02 -o hi hi.c`
- **THEN** a usage line appears and neither `hi` nor `.hi.asm` is written
