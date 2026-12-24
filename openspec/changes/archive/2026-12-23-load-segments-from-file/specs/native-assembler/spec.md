# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: asm writes up to 32 segments
`asm` MUST accept `.overlay 0` to `.overlay 31` and write the same extended image as the host assembler. It MUST leave no temporary segment file behind, on success or failure.

#### Scenario: First and last file segment
- **GIVEN** a source with `.overlay 6` and `.overlay 31` sections
- **WHEN** `asm` assembles it
- **THEN** the image equals the one the host builds
- **AND** the directory holds only the source and the image
