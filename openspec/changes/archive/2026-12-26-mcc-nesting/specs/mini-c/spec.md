# Spec Delta

## ADDED Requirements

### Requirement: Deep nesting works or is an error
mcc MUST compile eight parentheses, calls or `if` statements inside one another. A source that nests deeper than its stack allows MUST stop with `nested too deeply` and the line, and MUST NOT crash the compiler.

#### Scenario: Eight deep
- **WHEN** a program computes `(1+(1+(1+(1+(1+(1+(1+(1+x))))))))` with `x` 1
- **THEN** it compiles and the value is 9

#### Scenario: Twenty deep
- **WHEN** a source has 20 calls inside one another on line 4
- **THEN** mcc reports `file.c:4: nested too deeply` and writes no `.asm` file
