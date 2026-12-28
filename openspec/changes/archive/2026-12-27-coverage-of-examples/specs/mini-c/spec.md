# Spec Delta

## ADDED Requirements

### Requirement: The assembly can name the lines of the source
With `-g`, `mcc` MUST write a comment `;@line file` before the code of each statement, and before what a statement adds behind another one inside it. `;@0` MUST end them. The assembled bytes MUST be the same as without `-g`.

#### Scenario: A loop
- **WHEN** `mcc -g` compiles a `while` on line 4 whose body is on line 5
- **THEN** the jump back stands behind `;@4 t.c`
