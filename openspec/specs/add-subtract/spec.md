# add-subtract Specification

## Purpose

Adds and subtracts a memory byte and carry in binary or NMOS decimal 6502 arithmetic so a program can update A, C, V, N, and Z.

## Requirements

### Requirement: ADC immediate adds the operand and carry
`ADC` immediate (`$69`) MUST be two bytes. It MUST set A to the low 8 bits of A plus the operand plus carry (0 or 1). It MUST set C when that sum is greater than 255, set N from bit 7 of A, and set Z when A is zero. It MUST NOT change memory except the instruction bytes at the program counter.

#### Scenario: Add with carry clear
- **GIVEN** the accumulator is $01
- **AND** carry is clear
- **WHEN** the processor executes `$69 $01`
- **THEN** the accumulator is $02
- **AND** carry is clear
- **AND** overflow is clear
- **AND** the program counter is $0002

#### Scenario: Add produces carry
- **GIVEN** the accumulator is $FF
- **AND** carry is clear
- **WHEN** the processor executes `$69 $01`
- **THEN** the accumulator is $00
- **AND** carry is set
- **AND** the zero flag is set
- **AND** overflow is clear

#### Scenario: Add includes incoming carry
- **GIVEN** the accumulator is $00
- **AND** carry is set
- **WHEN** the processor executes `$69 $00`
- **THEN** the accumulator is $01
- **AND** carry is clear

### Requirement: ADC sets overflow on signed overflow
`ADC` MUST set V when both addends (A and M, after adding carry into the sum) have the same sign and the result has the opposite sign. It MUST clear V when the signed result fits in 8 bits.

#### Scenario: Positive plus positive overflows
- **GIVEN** the accumulator is $7F
- **AND** carry is clear
- **WHEN** the processor executes `$69 $01`
- **THEN** the accumulator is $80
- **AND** overflow is set
- **AND** the negative flag is set
- **AND** carry is clear

#### Scenario: Negative plus negative overflows
- **GIVEN** the accumulator is $80
- **AND** carry is clear
- **WHEN** the processor executes `$69 $80`
- **THEN** the accumulator is $00
- **AND** overflow is set
- **AND** carry is set
- **AND** the zero flag is set

### Requirement: ADC zero page and absolute add a memory byte
`ADC` zero page (`$65`) MUST be two bytes and MUST add `memory[operand]`. `ADC` absolute (`$6D`) MUST be three bytes, little-endian address, and MUST add that memory byte. Neither MUST change the source memory byte.

#### Scenario: Zero-page ADC
- **GIVEN** the accumulator is $01
- **AND** carry is clear
- **AND** memory $10 is $02
- **WHEN** the processor executes `$65 $10`
- **THEN** the accumulator is $03
- **AND** memory $10 is $02
- **AND** the program counter is $0002

#### Scenario: Absolute ADC
- **GIVEN** the accumulator is $01
- **AND** carry is clear
- **AND** memory $2000 is $02
- **WHEN** the processor executes `$6D $00 $20`
- **THEN** the accumulator is $03
- **AND** memory $2000 is $02
- **AND** the program counter is $0003

### Requirement: SBC immediate subtracts with borrow
`SBC` immediate (`$E9`) MUST be two bytes. It MUST set A to the low 8 bits of A minus the operand minus (1 if carry is clear, else 0). It MUST set C when there is no borrow (the 9-bit difference is >= 0), set N from bit 7 of A, and set Z when A is zero.

#### Scenario: Subtract with carry set
- **GIVEN** the accumulator is $03
- **AND** carry is set
- **WHEN** the processor executes `$E9 $01`
- **THEN** the accumulator is $02
- **AND** carry is set
- **AND** overflow is clear
- **AND** the program counter is $0002

#### Scenario: Subtract with carry clear borrows
- **GIVEN** the accumulator is $00
- **AND** carry is clear
- **WHEN** the processor executes `$E9 $00`
- **THEN** the accumulator is $FF
- **AND** carry is clear
- **AND** the negative flag is set

#### Scenario: Subtract equal with carry set
- **GIVEN** the accumulator is $42
- **AND** carry is set
- **WHEN** the processor executes `$E9 $42`
- **THEN** the accumulator is $00
- **AND** carry is set
- **AND** the zero flag is set

### Requirement: SBC sets overflow on signed overflow
`SBC` MUST set V when the signed difference does not fit in 8 bits, matching 6502 binary SBC.

#### Scenario: Negative minus positive overflows
- **GIVEN** the accumulator is $80
- **AND** carry is set
- **WHEN** the processor executes `$E9 $01`
- **THEN** the accumulator is $7F
- **AND** overflow is set
- **AND** carry is set

### Requirement: SBC zero page and absolute subtract a memory byte
`SBC` zero page (`$E5`) MUST be two bytes and MUST subtract `memory[operand]`. `SBC` absolute (`$ED`) MUST be three bytes, little-endian address, and MUST subtract that memory byte. Neither MUST change the source memory byte.

#### Scenario: Zero-page SBC
- **GIVEN** the accumulator is $05
- **AND** carry is set
- **AND** memory $10 is $02
- **WHEN** the processor executes `$E5 $10`
- **THEN** the accumulator is $03
- **AND** memory $10 is $02
- **AND** the program counter is $0002

#### Scenario: Absolute SBC
- **GIVEN** the accumulator is $05
- **AND** carry is set
- **AND** memory $2000 is $02
- **WHEN** the processor executes `$ED $00 $20`
- **THEN** the accumulator is $03
- **AND** memory $2000 is $02
- **AND** the program counter is $0003

### Requirement: A missing ADC or SBC operand leaves state unchanged
When `$69`, `$65`, `$E9`, or `$E5` is given without an operand, or `$6D` or `$ED` is given with fewer than two operand bytes, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: ADC immediate without operand
- **GIVEN** the accumulator is $11
- **WHEN** the processor is given only the byte `$69`
- **THEN** execution fails
- **AND** the accumulator is $11
- **AND** the program counter is $0000

#### Scenario: SBC absolute with one operand byte
- **GIVEN** the accumulator is $11
- **WHEN** the processor is given `$ED $00`
- **THEN** execution fails
- **AND** the accumulator is $11
- **AND** the program counter is $0000

### Requirement: ADC remaining modes add a memory byte
`ADC` zp,X (`$75`), abs,X (`$7D`), abs,Y (`$79`), `(ind,X)` (`$61`), and `(ind),Y` (`$71`) MUST use the same effective-address rules as the matching LDA mode, including NMOS zero-page wrap and a page-cross extra cycle on abs,X/Y and `(ind),Y`. Each MUST add that memory byte with carry using the same binary A, C, V, N, and Z rules as immediate ADC, and MUST NOT write the source byte.

#### Scenario: ADC zp,X
- **GIVEN** the accumulator is $01
- **AND** carry is clear
- **AND** X is $01
- **AND** memory $11 is $02
- **WHEN** the processor executes `$75 $10`
- **THEN** the accumulator is $03
- **AND** memory $11 is $02

#### Scenario: ADC (ind),Y
- **GIVEN** the accumulator is $01
- **AND** carry is clear
- **AND** Y is $01
- **AND** memory $10 is $00
- **AND** memory $11 is $20
- **AND** memory $2001 is $02
- **WHEN** the processor executes `$71 $10`
- **THEN** the accumulator is $03

### Requirement: SBC remaining modes subtract a memory byte
`SBC` zp,X (`$F5`), abs,X (`$FD`), abs,Y (`$F9`), `(ind,X)` (`$E1`), and `(ind),Y` (`$F1`) MUST use the same effective-address rules as the matching LDA mode, including a page-cross extra cycle on abs,X/Y and `(ind),Y`. Each MUST subtract that memory byte using the same binary A, C, V, N, and Z rules as immediate SBC, and MUST NOT write the source byte.

#### Scenario: SBC zp,X
- **GIVEN** the accumulator is $05
- **AND** carry is set
- **AND** X is $01
- **AND** memory $11 is $02
- **WHEN** the processor executes `$F5 $10`
- **THEN** the accumulator is $03

#### Scenario: Incomplete ADC abs,X leaves state unchanged
- **GIVEN** the accumulator is $11
- **WHEN** the processor is given `$7D $00`
- **THEN** execution fails
- **AND** the accumulator is $11
- **AND** the program counter is $0000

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
