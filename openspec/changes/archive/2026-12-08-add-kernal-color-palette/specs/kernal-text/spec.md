# Spec Delta

## ADDED Requirements

### Requirement: SETCOL stores packed color
JSR to `$FFD8` MUST store the accumulator in zero page `$26`. It MUST NOT write glyph RAM, color RAM, or palette RAM.

#### Scenario: Packed color is set
- **GIVEN** a computer
- **AND** memory `$26` is `$00`
- **AND** the accumulator is `$70`
- **WHEN** the program JSRs `$FFD8` then RTS from `$0C00`
- **THEN** memory `$26` is `$70`
- **AND** memory `$0400` is `$00`

### Requirement: GETCOL returns packed color
JSR to `$FFDB` MUST load zero page `$26` into the accumulator. It MUST NOT write `$26`, glyph RAM, color RAM, or palette RAM.

#### Scenario: Packed color is returned
- **GIVEN** a computer
- **AND** memory `$26` is `$12`
- **WHEN** the program JSRs `$FFDB` then RTS from `$0C00`
- **THEN** the accumulator is `$12`
- **AND** memory `$26` is `$12`

### Requirement: SETPAL writes one RGBA slot
JSR to `$FFDE` MUST copy four bytes from the pointer in `$0A`/`$0B` into `$E000 + (X × 4)` when X is 0–15. It MUST NOT write `$E040`. When X is 16 or more, it MUST leave palette RAM unchanged.

#### Scenario: Slot 1 is replaced
- **GIVEN** a computer
- **AND** memory `$0A` is `$00`
- **AND** memory `$0B` is `$0C`
- **AND** memory `$0C00` through `$0C03` is `$11 $22 $33 $44`
- **AND** X is `$01`
- **WHEN** the program JSRs `$FFDE` then RTS from `$0C10`
- **THEN** memory `$E004` is `$11`
- **AND** memory `$E005` is `$22`
- **AND** memory `$E006` is `$33`
- **AND** memory `$E007` is `$44`
- **AND** memory `$E040` is `$00`

#### Scenario: Out of range leaves the table
- **GIVEN** a computer
- **AND** memory `$E000` is `$AA`
- **AND** X is `$10`
- **WHEN** the program JSRs `$FFDE` then RTS from `$0C00`
- **THEN** memory `$E000` is `$AA`

### Requirement: GETPAL reads one RGBA slot
JSR to `$FFE1` MUST copy four bytes from `$E000 + (X × 4)` to the pointer in `$0A`/`$0B` when X is 0–15. When X is 16 or more, it MUST leave that destination unchanged.

#### Scenario: Slot 0 is copied out
- **GIVEN** a computer
- **AND** memory `$E000` through `$E003` is `$01 $02 $03 $04`
- **AND** memory `$0A` is `$10`
- **AND** memory `$0B` is `$0C`
- **AND** X is `$00`
- **WHEN** the program JSRs `$FFE1` then RTS from `$0C20`
- **THEN** memory `$0C10` is `$01`
- **AND** memory `$0C11` is `$02`
- **AND** memory `$0C12` is `$03`
- **AND** memory `$0C13` is `$04`

## MODIFIED Requirements

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`. It MUST NOT write `$FFFA`–`$FFFF`. SETPAL MAY write `$E000`–`$E03F`. Other kernal entry points MUST NOT write the palette. Kernal code MUST NOT write `$E040`.

#### Scenario: Vector bytes untouched
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FFFA` is `$AA`
- **AND** memory `$FFD2` is a JMP or JSR opcode
