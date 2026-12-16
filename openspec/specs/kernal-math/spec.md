# kernal-math Specification

## Purpose

Gives 6502 programs unsigned and signed divide and an unsigned integer square-root so fixed-point gravity can form `r` and `1/r³`.

## Requirements

### Requirement: UDIV divides a 32-bit numerator by 16 bits
JSR `$FFB6` MUST divide unsigned `$04`–`$07` (little-endian 32-bit) by unsigned `$00`/`$01` (16-bit). The 16-bit quotient MUST land in `$04`/`$05` and the 16-bit remainder in `$06`/`$07`. A zero divisor MUST leave those eight bytes unchanged and set carry. A numerator whose high word `$06`/`$07` is not below the divisor has a quotient over 16 bits: UDIV MUST then leave the eight bytes unchanged and set carry.

#### Scenario: 1000 divided by 10
- **GIVEN** a computer with kernal loaded
- **AND** `$04`–`$07` are `$E8 $03 $00 $00`
- **AND** `$00`/`$01` are `$0A $00`
- **WHEN** the program JSRs `$FFB6`
- **THEN** `$04`/`$05` are `$64 $00`
- **AND** `$06`/`$07` are `$00 $00`
- **AND** carry is clear

#### Scenario: Divide by zero
- **GIVEN** a computer with kernal loaded
- **AND** `$00`/`$01` are `$00 $00`
- **AND** `$04` is `$01`
- **WHEN** the program JSRs `$FFB6`
- **THEN** `$04` is `$01`
- **AND** carry is set

### Requirement: SDIV divides signed 32-bit by signed 16-bit
JSR `$FFB9` MUST treat `$04`–`$07` as a signed 32-bit numerator and `$00`/`$01` as a signed 16-bit divisor, put the signed 16-bit quotient in `$04`/`$05`, and set carry on a zero divisor without writing the quotient. When the quotient needs over 16 bits, SDIV MUST set carry; the numerator and divisor are then left as their absolute values.

#### Scenario: Negative over positive
- **GIVEN** a computer with kernal loaded
- **AND** `$04`–`$07` are `$FE $FF $FF $FF`
- **AND** `$00`/`$01` are `$02 $00`
- **WHEN** the program JSRs `$FFB9`
- **THEN** `$04`/`$05` are `$FF $FF`
- **AND** carry is clear

### Requirement: USQRT returns the integer square-root
JSR `$FFBC` MUST take unsigned 16-bit `$00`/`$01` and store `floor(sqrt(n))` in `$00`/`$01`.

#### Scenario: Square-root of 100
- **GIVEN** a computer with kernal loaded
- **AND** `$00`/`$01` are `$64 $00`
- **WHEN** the program JSRs `$FFBC`
- **THEN** `$00`/`$01` are `$0A $00`
