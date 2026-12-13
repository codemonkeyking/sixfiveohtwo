# Spec Delta

## ADDED Requirements

### Requirement: Decimal ADC adds packed BCD
When D is set, every `ADC` mode MUST add the operand and carry as two packed BCD digits, following the NMOS 6502. A MUST be the low byte of the decimal-corrected sum and C MUST be set when that sum is 100 or more, for valid and invalid BCD inputs alike. Z MUST come from the binary sum A + M + C. N MUST be bit 7 and V MUST be signed overflow of the intermediate sum after the low-digit correction and before the high-digit correction. Decimal ADC MUST NOT add a cycle.

#### Scenario: Decimal carry between digits
- **GIVEN** decimal is set
- **AND** the accumulator is $09
- **AND** carry is clear
- **WHEN** the processor executes `$69 $01`
- **THEN** the accumulator is $10
- **AND** carry is clear

#### Scenario: Decimal wrap with NMOS flags
- **GIVEN** decimal is set
- **AND** the accumulator is $99
- **AND** carry is clear
- **WHEN** the processor executes `$69 $01`
- **THEN** the accumulator is $00
- **AND** carry is set
- **AND** the zero flag is clear
- **AND** the negative flag is set

### Requirement: Decimal SBC subtracts packed BCD
When D is set, every `SBC` mode MUST subtract the operand and borrow (inverted carry) as two packed BCD digits, following the NMOS 6502. A MUST be the decimal-corrected difference. N, V, Z, and C MUST equal the flags of binary SBC on the same inputs. Decimal SBC MUST NOT add a cycle.

#### Scenario: Decimal borrow between digits
- **GIVEN** decimal is set
- **AND** the accumulator is $40
- **AND** carry is set
- **WHEN** the processor executes `$E9 $13`
- **THEN** the accumulator is $27
- **AND** carry is set

#### Scenario: Decimal wrap below zero
- **GIVEN** decimal is set
- **AND** the accumulator is $00
- **AND** carry is set
- **WHEN** the processor executes `$E9 $01`
- **THEN** the accumulator is $99
- **AND** carry is clear
- **AND** the negative flag is set
