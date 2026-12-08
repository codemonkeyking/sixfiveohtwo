# Spec Delta

## ADDED Requirements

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
