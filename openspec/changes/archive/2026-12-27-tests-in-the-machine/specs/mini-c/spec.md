# Spec Delta

## ADDED Requirements

### Requirement: A header is read once
`mcc` MUST read a header of `/lib/mcc` at its first `#include <name.h>` only.

#### Scenario: A type is in the header
- **WHEN** a program includes `<stdio.h>` twice
- **THEN** it compiles

### Requirement: A NUL inside a string
A string literal MAY have `\0` inside, and MUST NOT change what other literals are.

#### Scenario: Three strings
- **WHEN** a program has `"a\0b"` and then prints `"first"`
- **THEN** `first` is printed
