# Spec Delta

## ADDED Requirements

### Requirement: A missing value is named as such
Where a branch, an immediate operand or a `.byte` list needs a value and has nothing, the assembler MUST report `missing value` and MUST leave memory unchanged. This includes the branches that grow.

#### Scenario: A branch without a target
- **WHEN** a line that is only `JNE`, or only `BNE`, is assembled
- **THEN** the error is `missing value`

#### Scenario: Nothing behind the number sign
- **WHEN** `LDA #` is assembled
- **THEN** the error is `missing value`

#### Scenario: A list that ends with a comma
- **WHEN** `.byte 1,` is assembled
- **THEN** the error is `missing value`
