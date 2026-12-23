# Spec Delta

## MODIFIED Requirements

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`, except the block entries and the routines behind them, which MUST lie within `$E400`–`$E7FF`, and the shape entries and the routines behind them, which MUST lie within `$DF8E`–`$E7FF`. It MUST NOT write `$FFFA`–`$FFFF`. SETPAL MAY write the palette at text bank `$1300`–`$16FF`. Other kernal entry points MUST NOT write the palette. Kernal code MUST NOT write text bank `$1700` or above, and MUST NOT write any address in the ROM `$D000`–`$FFFF` other than the I/O-page switches and `BANKSEL`.

#### Scenario: Vector bytes untouched
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FFFA` is `$AA`
- **AND** memory `$FFD2` is a JMP or JSR opcode

#### Scenario: Block entries have a jump table
- **WHEN** the kernal is loaded
- **THEN** `$E400`, `$E403`, `$E406` and `$E409` each hold a JMP opcode

#### Scenario: Shape entries have a jump table
- **WHEN** the kernal is loaded
- **THEN** `$E3F1`, `$E3F4`, `$E3F7`, `$E3FA` and `$E3FD` each hold a JMP opcode

## ADDED Requirements

### Requirement: Include names the shape entries
`include/kernal.asm` MUST define `KOVAL` `$E3F1`, `KRECT` `$E3F4`, `KFRECT` `$E3F7`, `KPOLY` `$E3FA` and `KFPOLY` `$E3FD`, and names for the polygon table and work-area pointers, each with a comment. It MUST still emit no bytes.

#### Scenario: Include names FPOLY
- **WHEN** a program uses `.include` of `include/kernal.asm` then `JSR KFPOLY`
- **THEN** the assembled JSR operand is `$E3FD`
