# Spec Delta

## MODIFIED Requirements

### Requirement: Accepted syntax
`asm` MUST accept every mnemonic and addressing mode the host assembler encodes, labels (with or without a following instruction), `name = value`, `* = value` and `.org value`, `.byte` lists, `.text "string"`, values written as decimal, `$hex`, a label or name, `<value`, `>value` and `value+offset`, `.macro` definitions with parameters, and `.include "path"`. A forward reference to a label MUST resolve. A zero-page operand MUST use the zero-page encoding exactly where the host assembler does.

#### Scenario: Forward branch and low/high bytes
- **GIVEN** `BNE done`, `LDA #<table`, `LDA #>table`, `done:` and `table:` defined after use
- **WHEN** `asm` assembles the file
- **THEN** the branch offset and the two immediates are the values the host assembler writes

#### Scenario: Root-absolute include
- **GIVEN** a source with `.include "/lib/mcc/stdio.asm"`
- **WHEN** `asm` assembles it
- **THEN** the file is read from `/lib/mcc/stdio.asm` and its lines are assembled in place

## ADDED Requirements

### Requirement: Names of values
In `asm`, the name in `name = value` MAY have any length, and the name of an instruction there MUST be an error.

#### Scenario: The name of an instruction
- **WHEN** `asm` assembles a source with `LDA = 5`
- **THEN** it reports an error
