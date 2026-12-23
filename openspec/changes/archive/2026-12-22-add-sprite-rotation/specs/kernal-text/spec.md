# Spec Delta

## ADDED Requirements

### Requirement: Include names the turning entries
`include/kernal.asm` MUST define `KSPRTURN` `$EDF4`, `KTRNDRAW` `$EDF1`, and `TXTURNED` `$3000` for the turned pictures' offset in bank 1, each with a comment. It MUST still emit no bytes.

#### Scenario: Include names SPRTURN
- **WHEN** a program uses `.include` of `include/kernal.asm` then `JSR KSPRTURN`
- **THEN** the assembled JSR operand is `$EDF4`

## MODIFIED Requirements

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`, except the block entries and the routines behind them, which MUST lie within `$E400`–`$E7FF`, the shape entries and the routines behind them, which MUST lie within `$DF8E`–`$E7FF`, and the sprite entries and the routines behind them, which MUST lie within `$E9C2`–`$EDFF`. It MUST NOT write `$FFFA`–`$FFFF`. SETPAL MAY write the palette at text bank `$1300`–`$16FF`. Other kernal entry points MUST NOT write the palette. Kernal code MUST NOT write text bank `$1700` or above, except that SPRPUT and SPRPLOT write the sprites at `$2000`–`$2FFF` and SPRTURN writes the turned pictures at `$3000`–`$77FF`, and MUST NOT write any address in the ROM `$D000`–`$FFFF` other than the I/O-page switches and `BANKSEL`.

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

#### Scenario: Sprite entries have a jump table
- **WHEN** the kernal is loaded
- **THEN** `$EDF1`, `$EDF4`, `$EDF7`, `$EDFA` and `$EDFD` each hold a JMP opcode
