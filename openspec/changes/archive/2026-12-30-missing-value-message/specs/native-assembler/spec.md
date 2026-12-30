# Spec Delta

## MODIFIED Requirements

### Requirement: Both assemblers refuse the same lines
`asm` MUST refuse a line exactly when the host assembler does, and with the same message behind its `file:line:`. Only `GO`, and the limits on the length of lines and names and on the number of macros, are different.

#### Scenario: Odd lines
- **GIVEN** 400 lines from a fixed seed, with modes that do not exist, values that do not fit and malformed directives
- **WHEN** both assemblers get each of them
- **THEN** both refuse it for the same reason, or both write the same bytes

#### Scenario: A branch that grows, without a target
- **GIVEN** a source whose third line is only `JNE`
- **WHEN** `asm bad.asm` assembles it
- **THEN** it prints `bad.asm:3: missing value`
