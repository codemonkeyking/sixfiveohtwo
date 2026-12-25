# Spec Delta

## ADDED Requirements

### Requirement: Both hosts serve the same files
Given equal roots and the same operations, both hosts MUST give the same results, error numbers, names and bytes, and MUST leave equal roots.

#### Scenario: Random operations
- **GIVEN** two copies of a root with files, directories and symlinks
- **WHEN** both hosts get the same random opens, reads, writes, seeks, renames, removals, redirects and pipes
- **THEN** every result is equal
- **AND** the two roots hold the same files with the same contents

#### Scenario: Symlink out of the root
- **GIVEN** a symlink in the root to a file outside it
- **WHEN** a program opens it
- **THEN** both refuse it with `EACCES`

### Requirement: Both hosts load the same programs
For the same source or binary in the root, both hosts MUST hand the shell the same image, or refuse it with the same error number and text.

#### Scenario: Program that writes OS memory
- **WHEN** both are asked to run a source whose origin is `$0400`
- **THEN** both refuse it with the same text

### Requirement: Both hosts run sessions alike
The same keys typed into a session with an equal root MUST give the same output, the same screen, and equal registers, cycle totals, memory and aux banks.

#### Scenario: Shell session
- **WHEN** both boot the shell and get lines that list, copy, pipe, redirect and run programs
- **THEN** output, screen, machine and root are equal after each line

#### Scenario: Monitor session
- **WHEN** both get the same monitor commands
- **THEN** output and machine are equal after each command

### Requirement: Both hosts compile C alike
The same C source and toolchain MUST give the same image or the same error text in both. An entry of the compile cache that one host wrote MUST be usable by the other.

#### Scenario: Shared cache
- **GIVEN** a C program that the Go host compiled and saved
- **WHEN** the Rust host compiles it with the same cache directory
- **THEN** it takes the saved image and runs no compiler

#### Scenario: Include outside the root
- **WHEN** both compile a source that includes a file outside the mounted root
- **THEN** both refuse it with the same text
