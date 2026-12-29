# Spec Delta

## MODIFIED Requirements

### Requirement: cc runs the stages the input needs
`cc file.c` MUST queue `cpp`, then `mcc`, then `asm`, so the shell runs them in order after `cc` returns, and the result MUST be a load image (ADR 0066) at the `-o` path, or `a.out` in the current directory. `cc file.asm` MUST queue `asm` only. Any other extension MUST print a usage line, exit nonzero and write nothing.

#### Scenario: Compile a C file
- **GIVEN** a root holding `hi.c` and the `cpp`, `mcc` and `asm` images in `/bin`
- **WHEN** the operator enters `cc -o hi.img hi.c`
- **THEN** `.hi.i`, `.hi.asm` and `hi.img` exist and `./hi.img` runs the program

#### Scenario: Default output name
- **WHEN** the operator enters `cc hi.c`
- **THEN** the image is `a.out`

## ADDED Requirements

### Requirement: cc leaves its intermediate files
A full build MUST keep its intermediate files beside the source as `.name.i` and `.name.asm`, so it never overwrites a `name.asm` written by hand; `-E` and `-S` MUST leave `name.i` and `name.asm`. The files MUST be left in place.

#### Scenario: A file written by hand is safe
- **GIVEN** a root holding `hi.c` and a `hi.asm` written by hand
- **WHEN** the operator enters `cc hi.c`
- **THEN** `hi.asm` is unchanged
- **AND** `.hi.i` and `.hi.asm` exist
