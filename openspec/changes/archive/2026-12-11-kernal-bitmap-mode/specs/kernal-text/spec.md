# Spec Delta

## MODIFIED Requirements

### Requirement: SETPAL writes one RGBA slot
JSR to `$FFDE` MUST copy four bytes from the pointer in `$0A`/`$0B` into `$E000 + (X × 4)` when X is 0–255. It MUST NOT write `$E400`.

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
- **AND** memory `$E400` is `$00`

#### Scenario: Slot 255 is replaced
- **GIVEN** a computer
- **AND** memory `$0A` is `$00`
- **AND** memory `$0B` is `$0C`
- **AND** memory `$0C00` through `$0C03` is `$51 $52 $53 $54`
- **AND** X is `$FF`
- **WHEN** the program JSRs `$FFDE` then RTS from `$0C10`
- **THEN** memory `$E3FC` is `$51`
- **AND** memory `$E3FF` is `$54`

### Requirement: GETPAL reads one RGBA slot
JSR to `$FFE1` MUST copy four bytes from `$E000 + (X × 4)` to the pointer in `$0A`/`$0B` when X is 0–255.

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

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`. It MUST NOT write `$FFFA`–`$FFFF`. SETPAL MAY write `$E000`–`$E3FF`. Other kernal entry points MUST NOT write the palette. Kernal code MUST NOT write `$E400`.

#### Scenario: Vector bytes untouched
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FFFA` is `$AA`
- **AND** memory `$FFD2` is a JMP or JSR opcode

### Requirement: Shared kernal include documents entries and zero page
The repository MUST ship `include/kernal.asm`. That file MUST comment each kernal jump-table and RDKEY address and MUST define `=` names for those addresses and for cursor column `$24`, row `$25`, packed color `$26`, key latch `$27`, video mode `$28`, HPLOT X `$12`/`$13`, RAMWRT/RAMRD/PAGE2 at `$C002`–`$C005` and `$C054`/`$C055`, palette pointer `$0A/$0B`, RND seed `$0C/$0D`, and WRAP text pointer `$0E`/`$0F`. It MUST emit no instruction bytes.

#### Scenario: Include names CLS
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KCLS`
- **THEN** the assembled JSR operand is `$FFE7`

#### Scenario: Include names packed color
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `LDA PACKCOL`
- **THEN** the assembled operand is `$26`

#### Scenario: Include names WRAP
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KWRAP`
- **THEN** the assembled JSR operand is `$FFCF`

#### Scenario: Include names GRAPH
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KGRAPH`
- **THEN** the assembled JSR operand is `$FFC3`
