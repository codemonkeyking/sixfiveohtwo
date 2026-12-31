# processor-comparison Specification

## Purpose

Measures the same programs on the 6502, 65C02, 68000 and 68030, and reports their cycles, bytes and time with what each number assumes.

## Requirements

### Requirement: The report compares four processors
`docs/processors.md` MUST give, for each program and processor, the cycles of one run, the bytes of its code, and the time at a stated clock rate. Code by hand and code of a compiler MUST be told apart.

#### Scenario: A reader looks up the sieve
- **WHEN** a reader looks for `sieve` in the report
- **THEN** it has cycles, bytes and time for the 6502, 65C02, 68000 and 68030
- **AND** each number says whether the code is by hand or of a compiler

### Requirement: The report says what its numbers assume
The report MUST state the clock rate chosen for each processor with its source, the width and speed of the memory, the versions and options of the compilers, the version of the emulator, and what is known of its accuracy.

#### Scenario: Cycles of the 68030
- **WHEN** a reader looks at a number of the 68030
- **THEN** the report says whether the caches were on, how many clocks a bus cycle took, and that the clocks are a model from the manual

### Requirement: Every program gives the same result
Each version of a program MUST give the result that `mcc`'s version gives on the 6502. A version with another result MUST fail the measurement and MUST NOT be reported.

#### Scenario: A wrong routine by hand
- **WHEN** the 68000 version of `crc` gives another result than 533
- **THEN** the measurement fails and names the program, the processor and both results

### Requirement: Bytes count the same parts
The bytes of a program MUST be those of its work and of the helpers it calls. They MUST NOT include startup, output or the operating system on any processor.

#### Scenario: A program without printing
- **WHEN** the bytes of `sieve` are measured on the 6502 and on the 68000
- **THEN** neither number includes `printf` or the startup code

### Requirement: Cycles are those of a repeated run
The cycles of a program MUST be those of one run after the first, without loading and startup, so that caches are warm in the same way for each program.

#### Scenario: Three runs and one
- **WHEN** a program is measured
- **THEN** its cycles are half the difference between three runs and one run

### Requirement: The 68030 is measured with its caches on and off
Each program on the 68030 MUST be measured with both caches on and with both off, and each of these with fast and with slow memory. The memory manager MUST be off.

#### Scenario: Four numbers
- **WHEN** the report shows a program on the 68030
- **THEN** it has its cycles for caches on and off, with fast and with slow memory

### Requirement: The measurement can be repeated
`make compare` MUST measure every program on every processor and fail if a number differs from the recorded one. If a tool is missing, it MUST fail before it measures and say how to get that tool.

#### Scenario: No compiler for the 68000
- **WHEN** `make compare` runs without `m68k-elf-gcc`
- **THEN** it fails, names the tool, and says how to install it

#### Scenario: A number has changed
- **WHEN** a program takes other cycles than the recorded ones
- **THEN** `make compare` fails and names the program, the processor and both numbers

### Requirement: The usual gates need no foreign tools
`make test` MUST check the recorded numbers of the 6502 and the 65C02, and MUST pass on a computer without a compiler or an emulator for the 68000.

#### Scenario: A fresh clone
- **WHEN** `make test` runs where no tool for the 68000 is installed
- **THEN** the numbers of the 6502 and 65C02 are checked and the gate can pass

### Requirement: Code of others stays outside
The emulator, the compiler and the test data of others MUST NOT be committed. What is downloaded MUST be pinned to a commit, and `NOTICE` MUST name it with its license.

#### Scenario: The emulator is fetched
- **WHEN** `make compare` needs the emulator and it is not there
- **THEN** it is fetched at the pinned commit into a directory that git ignores
