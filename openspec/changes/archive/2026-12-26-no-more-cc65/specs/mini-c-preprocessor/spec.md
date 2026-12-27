# Spec Delta

## ADDED Requirements

### Requirement: mcc builds cpp
`mcc` MUST compile `bin/cpp.c`, once `cpp` has preprocessed it, without an error, and the program it writes MUST be the `cpp` in `examples/bin`.

#### Scenario: Compile cpp
- **GIVEN** a root with the mini-C compiler and `bin/cpp.c`
- **WHEN** the operator enters `cpp bin/cpp.c > bin/cpp.i` and `mcc bin/cpp.i`
- **THEN** no error appears
- **AND** `bin/cpp.asm` exists

#### Scenario: The image is its source
- **WHEN** `asm` assembles that `bin/cpp.asm`
- **THEN** the image is `examples/bin/cpp`, byte for byte

## REMOVED Requirements

### Requirement: cpp is compilable by mcc
**Reason**: It compared with the build from cc65; see `mcc builds cpp`.
**Migration**: None.
