# Spec Delta

## ADDED Requirements

### Requirement: Include names divide, square-root, and FOVAL
`include/kernal.asm` MUST define `KUDIV` as `$FFB6`, `KSDIV` as `$FFB9`, `KUSQRT` as `$FFBC`, and `KFOVAL` as `$FF00`, plus oval radii `$18`/`$19` and `$1A`. It MUST still emit no instruction bytes.

#### Scenario: Include names UDIV
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KUDIV`
- **THEN** the assembled JSR operand is `$FFB6`

#### Scenario: Include names FOVAL
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KFOVAL`
- **THEN** the assembled JSR operand is `$FF00`
