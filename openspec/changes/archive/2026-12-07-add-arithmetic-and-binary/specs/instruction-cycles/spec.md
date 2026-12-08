# Spec Delta

## ADDED Requirements

### Requirement: Logic ADC SBC and CMP indexed cycle costs
Immediate AND, ORA, EOR, ADC, SBC, CMP, CPX, and CPY MUST add 2. Zero-page reads of those mnemonics plus BIT zp MUST add 3. zp,X reads MUST add 4. Absolute reads plus BIT abs MUST add 4. abs,X/Y reads MUST add 4 plus 1 on a page cross. `(ind,X)` MUST add 6. `(ind),Y` MUST add 5 plus 1 on a page cross.

#### Scenario: AND immediate costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$29 $00`
- **THEN** the cycle total is 2

#### Scenario: ADC abs,X page cross costs five cycles
- **GIVEN** X is $01
- **WHEN** the processor executes `$7D $FF $20`
- **THEN** the cycle total is 5

#### Scenario: CMP (ind),Y without a page cross costs five cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$D1 $00`
- **THEN** the cycle total is 5

### Requirement: Shift rotate and increment cycle costs
Accumulator ASL, LSR, ROL, ROR, INX, INY, DEX, and DEY MUST add 2. Zero-page RMW MUST add 5. zp,X RMW MUST add 6. Absolute RMW MUST add 6. abs,X RMW MUST add 7 even when the index crosses a page.

#### Scenario: ASL A costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$0A`
- **THEN** the cycle total is 2

#### Scenario: INC zero page costs five cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$E6 $10`
- **THEN** the cycle total is 5

#### Scenario: ASL abs,X costs seven cycles with a page cross
- **GIVEN** X is $01
- **WHEN** the processor executes `$1E $FF $20`
- **THEN** the cycle total is 7

#### Scenario: Incomplete INC abs,X adds no cycles
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given `$FE $00`
- **THEN** execution fails
- **AND** the cycle total is 2
