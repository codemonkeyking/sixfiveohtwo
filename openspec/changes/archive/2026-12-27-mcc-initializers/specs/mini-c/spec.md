# Spec Delta

## ADDED Requirements

### Requirement: Places in globals are constants
The initializer of a global pointer MUST accept the address of a place in a global: `&`, a name, and constant indexes and members behind it, or an array without the `&`, and then constants added or taken away in steps of what is pointed at. Anything whose address is not known before the program runs MUST be an error.

#### Scenario: An element
- **GIVEN** `int a[3] = { 1, 2, 3 }; int* p = &a[2]; int* q = a + 1;`
- **WHEN** `main` prints `*p` and `*q`
- **THEN** the screen shows `3` and `2`

#### Scenario: An index that is a variable
- **WHEN** `mcc` compiles `int* p = &a[i];` at file scope
- **THEN** it prints `file.c:line: not a constant`

### Requirement: An initializer that is cut gives a warning
When a constant initializer has bits that its type has no room for, mcc MUST print `file.c:line: warning: n does not fit`, keep the low bytes, and go on. It MUST NOT warn about a value that a cast has cut.

#### Scenario: Over a byte
- **WHEN** `mcc` compiles `unsigned char c = 300;` in line 2
- **THEN** it prints `file.c:2: warning: 300 does not fit`, and `c` starts with 44
