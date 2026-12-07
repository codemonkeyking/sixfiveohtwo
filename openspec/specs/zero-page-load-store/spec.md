# zero-page-load-store Specification

## Purpose

Moves the accumulator to and from the first 256 bytes of memory so a program can keep a value and read it back.

## Requirements

### Requirement: Store the accumulator on the zero page
The processor MUST execute `STA` zero page (`$85`) as a two-byte instruction. It MUST write the instruction bytes at the program counter, then write the accumulator to the zero-page address named by the operand. It MUST leave the accumulator, `N`, and `Z` unchanged, and MUST advance the program counter by 2, wrapping within 64KiB.

#### Scenario: Store a nonzero accumulator
- **GIVEN** the accumulator is `$42`, `N` is clear, and `Z` is clear
- **WHEN** the processor executes `$85 $10` from program counter `$0000`
- **THEN** memory `$0010` is `$42`
- **AND** memory `$0000` is `$85` and memory `$0001` is `$10`
- **AND** the accumulator is `$42`, `N` is clear, and `Z` is clear
- **AND** the program counter is `$0002`

#### Scenario: Store zero without changing flags
- **GIVEN** the accumulator is `$00`, `N` is set, and `Z` is clear
- **WHEN** the processor executes `$85 $01`
- **THEN** memory `$0001` is `$00`
- **AND** the accumulator is `$00`, `N` is set, and `Z` is clear

#### Scenario: Store to the last zero-page address
- **GIVEN** the accumulator is `$7F`
- **WHEN** the processor executes `$85 $FF`
- **THEN** memory `$00FF` is `$7F`
- **AND** the accumulator is `$7F`

#### Scenario: Store after the operand has been captured at the end of memory
- **GIVEN** the program counter is `$FFFF` and the accumulator is `$99`
- **WHEN** the processor executes `$85 $00`
- **THEN** memory `$FFFF` is `$85` and memory `$0000` is `$99`
- **AND** the program counter is `$0001`

#### Scenario: Missing store operand
- **GIVEN** the accumulator is `$11` and the program counter is `$0100`
- **WHEN** the processor is given only the byte `$85`
- **THEN** execution fails as an incomplete `STA` zero-page instruction
- **AND** the accumulator, flags, memory, and program counter are unchanged

### Requirement: Load the accumulator from the zero page
The processor MUST execute `LDA` zero page (`$A5`) as a two-byte instruction. It MUST copy the zero-page address named by the operand into the accumulator, set `N` from bit 7 of that value, and set `Z` when the value is zero. It MUST leave that memory byte unchanged and MUST advance the program counter by 2, wrapping within 64KiB.

#### Scenario: Load a value with bit 7 set
- **GIVEN** memory `$0020` is `$80`
- **WHEN** the processor executes `$A5 $20` from program counter `$0200`
- **THEN** the accumulator is `$80`, `N` is set, and `Z` is clear
- **AND** memory `$0020` is `$80`
- **AND** memory `$0200` is `$A5` and memory `$0201` is `$20`
- **AND** the program counter is `$0202`

#### Scenario: Load zero
- **GIVEN** memory `$0000` is `$00` and the accumulator is `$FF`
- **WHEN** the processor executes `$A5 $00`
- **THEN** the accumulator is `$00`, `N` is clear, and `Z` is set
- **AND** memory `$0000` is `$00`

#### Scenario: Missing load operand
- **GIVEN** the accumulator is `$11` and the program counter is `$0100`
- **WHEN** the processor is given only the byte `$A5`
- **THEN** execution fails as an incomplete `LDA` zero-page instruction
- **AND** the accumulator, flags, memory, and program counter are unchanged

### Requirement: A stored value can be loaded back
A program MUST be able to store the accumulator on the zero page and later load that same byte back into the accumulator.

#### Scenario: Store, replace the accumulator, then load
- **WHEN** the processor executes `$A9 $42 $85 $10 $A9 $00 $A5 $10` from a reset processor
- **THEN** the accumulator is `$42`, `N` is clear, and `Z` is clear
- **AND** memory `$0010` is `$42`
