# Spec Delta

## ADDED Requirements

### Requirement: A macro call must give every argument
A macro called with fewer arguments than it has parameters MUST be an error that names the macro and both counts, and MUST leave memory unchanged. Arguments beyond the parameters are ignored, as before.

#### Scenario: One argument missing
- **GIVEN** a macro `pair` with parameters `lo, hi`
- **WHEN** a source calls `pair 1`
- **THEN** the assembler reports that `pair` needs 2 arguments and got 1
- **AND** memory is unchanged
