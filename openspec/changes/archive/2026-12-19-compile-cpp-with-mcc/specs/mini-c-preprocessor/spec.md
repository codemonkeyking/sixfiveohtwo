## ADDED Requirements

### Requirement: cpp is compilable by mcc
`mcc` MUST compile `bin/cpp.c`, once `cpp` has preprocessed it, without an error, and the program it writes MUST preprocess a source to the same text as the cc65-built `cpp`.

#### Scenario: Compile cpp
- **GIVEN** a root with the mini-C compiler and `bin/cpp.c`
- **WHEN** the operator enters `cpp bin/cpp.c > bin/cpp.i` and `mcc bin/cpp.i`
- **THEN** no error appears
- **AND** `bin/cpp.asm` exists

#### Scenario: Same output as the cc65 build
- **GIVEN** `bin/cpp.asm` written by `mcc`, and sources that use object-like and function-like macros and conditionals, among them `mcc`'s own
- **WHEN** the operator enters `cpp t.c > a.i` (before `bin/cpp.asm` exists) and `./bin/cpp.asm t.c > b.i`
- **THEN** `a.i` is the same as `b.i`
