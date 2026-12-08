# indexed-load-store Specification

## Purpose

Lets programs index load and store of A, X, and Y with zp,X/Y, abs,X/Y, (ind,X), and (ind),Y using NMOS zero-page wrap.

## Requirements

### Requirement: Zero-page indexed addresses wrap in page zero
`LDA` `$B5`, `STA` `$95`, `LDY` `$B4`, and `STY` `$94` MUST use `(operand + X) & $FF`. `LDX` `$B6` and `STX` `$96` MUST use `(operand + Y) & $FF`. Each MUST be two bytes and MUST advance PC by 2. Loads MUST set N and Z; stores MUST NOT.

#### Scenario: LDA zp,X wraps from $00FF
- **GIVEN** X is $01
- **AND** memory $0000 is $42
- **WHEN** the processor executes `$B5 $FF`
- **THEN** the accumulator is $42
- **AND** the program counter is $0002

#### Scenario: STX zp,Y writes without changing flags
- **GIVEN** X is $99
- **AND** Y is $10
- **AND** N is set
- **WHEN** the processor executes `$96 $00`
- **THEN** memory $0010 is $99
- **AND** X is $99
- **AND** the negative flag is set

### Requirement: Absolute indexed loads add a cycle on a page cross
`LDA` `$BD`/`$B9`, `LDX` `$BE`, and `LDY` `$BC` MUST be three bytes. The effective address MUST be `(base + index) & $FFFF`. They MUST load that byte, set N and Z, and MUST add one extra cycle when the high byte of the base and of the effective address differ.

#### Scenario: LDA abs,X without a page cross
- **GIVEN** X is $01
- **AND** memory $2001 is $80
- **WHEN** the processor executes `$BD $00 $20`
- **THEN** the accumulator is $80
- **AND** the negative flag is set
- **AND** the program counter is $0003

#### Scenario: LDA abs,Y crosses a page
- **GIVEN** Y is $01
- **AND** memory $2100 is $01
- **WHEN** the processor executes `$B9 $FF $20`
- **THEN** the accumulator is $01
- **AND** the program counter is $0003

### Requirement: Absolute indexed stores always take five cycles
`STA` `$9D` and `$99` MUST be three bytes. They MUST write A to `(base + index) & $FFFF`, MUST NOT change A, N, or Z, MUST advance PC by 3, and MUST NOT add a page-cross cycle.

#### Scenario: STA abs,X writes across a page
- **GIVEN** the accumulator is $42
- **AND** X is $01
- **WHEN** the processor executes `$9D $FF $20`
- **THEN** memory $2100 is $42
- **AND** the accumulator is $42
- **AND** the program counter is $0003

### Requirement: Indexed indirect wraps the pointer on the zero page
`LDA` `$A1` and `STA` `$81` MUST be two bytes. The pointer MUST start at `(operand + X) & $FF`. The high byte MUST be at `(pointer + 1) & $FF`. They MUST use that little-endian address. Loads MUST set N and Z; stores MUST NOT.

#### Scenario: LDA (ind,X) wraps the pointer high byte
- **GIVEN** X is $00
- **AND** memory $00FF is $00
- **AND** memory $0000 is $20
- **AND** memory $2000 is $7F
- **WHEN** the processor executes `$A1 $FF`
- **THEN** the accumulator is $7F
- **AND** the program counter is $0002

### Requirement: Indirect indexed adds Y to a zero-page pointer
`LDA` `$B1` and `STA` `$91` MUST be two bytes. The pointer MUST be at the operand; the high byte MUST be at `(operand + 1) & $FF`. The effective address MUST be `(pointer + Y) & $FFFF`. `LDA` MUST add one extra cycle when that add crosses a page. `STA` MUST NOT add that extra cycle.

#### Scenario: LDA (ind),Y without a page cross
- **GIVEN** Y is $02
- **AND** memory $0010 is $00
- **AND** memory $0011 is $20
- **AND** memory $2002 is $42
- **WHEN** the processor executes `$B1 $10`
- **THEN** the accumulator is $42
- **AND** the program counter is $0002

#### Scenario: STA (ind),Y writes across a page
- **GIVEN** the accumulator is $11
- **AND** Y is $01
- **AND** memory $0010 is $FF
- **AND** memory $0011 is $20
- **WHEN** the processor executes `$91 $10`
- **THEN** memory $2100 is $11
- **AND** the accumulator is $11

### Requirement: A missing operand leaves state unchanged
When any of `$B5`, `$95`, `$B4`, `$94`, `$B6`, `$96`, `$BD`, `$B9`, `$BE`, `$BC`, `$9D`, `$99`, `$A1`, `$81`, `$B1`, or `$91` is given with too few operand bytes, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: LDA abs,X with one operand byte
- **GIVEN** the program counter is $0800
- **WHEN** the processor is given `$BD $00`
- **THEN** execution fails
- **AND** the program counter is $0800
- **AND** memory $0800 is $00
