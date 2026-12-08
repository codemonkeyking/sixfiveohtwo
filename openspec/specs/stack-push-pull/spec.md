# stack-push-pull Specification

## Purpose

Lets a program push and pull the accumulator and packed processor status on the hardware stack without treating BRK as a hardware interrupt.

## Requirements

### Requirement: PHA pushes the accumulator
`PHA` (`$48`) MUST be one byte. It MUST push A onto page `$01`, decrement the stack pointer, and MUST NOT change A or flags.

#### Scenario: Push a loaded accumulator
- **GIVEN** the accumulator is `$42`
- **WHEN** the processor executes `$48`
- **THEN** memory `$01FF` is `$42`
- **AND** the stack pointer is `$FE`
- **AND** the accumulator is `$42`

### Requirement: PLA pulls the accumulator
`PLA` (`$68`) MUST be one byte. It MUST pull a byte into A, wrap the stack pointer, and set N and Z from that byte.

#### Scenario: Pull after PHA
- **GIVEN** the accumulator is `$42`
- **WHEN** the processor executes `$48` then `$A9 $00` then `$68`
- **THEN** the accumulator is `$42`
- **AND** the zero flag is clear
- **AND** the stack pointer is `$FF`

### Requirement: PHP pushes packed status with B and unused set
`PHP` (`$08`) MUST be one byte. It MUST push NV-BDIZC with bit 4 (B) and bit 5 (unused) set, then decrement the stack pointer. It MUST NOT change stored flags.

#### Scenario: PHP after SEC and LDA #$80
- **GIVEN** a reset processor
- **WHEN** the processor executes `$38 $A9 $80 $08`
- **THEN** memory `$01FF` is `$B1`
- **AND** the stack pointer is `$FE`

### Requirement: PLP restores stored flags from a packed byte
`PLP` (`$28`) MUST be one byte. It MUST pull a byte and set N, V, D, I, Z, and C from bits 7, 6, 3, 2, 1, and 0. It MUST ignore bits 4 and 5.

#### Scenario: PLP restores carry and interrupt-disable
- **GIVEN** a reset processor
- **AND** the stack holds `$05` at `$01FF` with stack pointer `$FE`
- **WHEN** the processor executes `$28`
- **THEN** carry is set
- **AND** interrupt-disable is set
- **AND** decimal is clear
- **AND** the stack pointer is `$FF`
