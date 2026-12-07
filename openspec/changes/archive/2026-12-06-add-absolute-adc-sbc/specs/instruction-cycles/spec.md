# Spec Delta

## MODIFIED Requirements

### Requirement: Each completed instruction adds its cycle cost
The processor MUST add cycles only for an instruction it completes. `LDA` immediate (`$A9`) MUST add 2. `LDA` zero page (`$A5`) MUST add 3. `STA` zero page (`$85`) MUST add 3. `RTS` (`$60`) MUST add 6. `BRK` (`$00`) MUST add 7. `CMP` immediate (`$C9`) MUST add 2. `CMP` zero page (`$C5`) MUST add 3. `BEQ` (`$F0`), `BNE` (`$D0`), `BCC` (`$90`), `BCS` (`$B0`), `BMI` (`$30`), `BPL` (`$10`), `BVC` (`$50`), and `BVS` (`$70`) MUST add 2 when not taken, 3 when taken in the same page, and 4 when taken to a different page. `CLC` (`$18`), `SEC` (`$38`), `CLV` (`$B8`), and `NOP` (`$EA`) MUST add 2. `LDA` absolute (`$AD`) and `STA` absolute (`$8D`) MUST add 4. `ADC` immediate (`$69`) and `SBC` immediate (`$E9`) MUST add 2. `ADC` zero page (`$65`) and `SBC` zero page (`$E5`) MUST add 3. `ADC` absolute (`$6D`) and `SBC` absolute (`$ED`) MUST add 4. The total MUST persist across later executions on the same processor.

#### Scenario: Immediate load costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A9 $42`
- **THEN** the cycle total is 2

#### Scenario: Zero-page load costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A5 $10`
- **THEN** the cycle total is 3

#### Scenario: Zero-page store costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$85 $10`
- **THEN** the cycle total is 3

#### Scenario: RTS costs six cycles
- **GIVEN** a reset processor
- **AND** the stack holds a return address
- **WHEN** the processor executes `$60`
- **THEN** the cycle total is 6

#### Scenario: BRK costs seven cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$00`
- **THEN** the cycle total is 7

#### Scenario: Immediate CMP costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$C9 $00`
- **THEN** the cycle total is 2

#### Scenario: Zero-page CMP costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$C5 $10`
- **THEN** the cycle total is 3

#### Scenario: A not-taken branch costs two cycles
- **GIVEN** a reset processor
- **AND** the zero flag is clear
- **WHEN** the processor executes `$F0 $02`
- **THEN** the cycle total is 2

#### Scenario: A taken same-page branch costs three cycles
- **GIVEN** a reset processor
- **AND** the zero flag is set
- **AND** the program counter is $0800
- **WHEN** the processor executes `$F0 $02`
- **THEN** the cycle total is 3

#### Scenario: A taken page-crossing branch costs four cycles
- **GIVEN** a reset processor
- **AND** the zero flag is set
- **AND** the program counter is $00FD
- **WHEN** the processor executes `$F0 $01`
- **THEN** the cycle total is 4
- **AND** the program counter is $0100

#### Scenario: CLC costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$18`
- **THEN** the cycle total is 2

#### Scenario: NOP costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$EA`
- **THEN** the cycle total is 2

#### Scenario: Absolute load costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$AD $00 $20`
- **THEN** the cycle total is 4

#### Scenario: Absolute store costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$8D $00 $20`
- **THEN** the cycle total is 4

#### Scenario: Immediate ADC costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$69 $00`
- **THEN** the cycle total is 2

#### Scenario: Zero-page ADC costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$65 $10`
- **THEN** the cycle total is 3

#### Scenario: Absolute ADC costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$6D $00 $20`
- **THEN** the cycle total is 4

#### Scenario: Immediate SBC costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$E9 $00`
- **THEN** the cycle total is 2

#### Scenario: Costs accumulate across instructions and executions
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A9 $42 $85 $10` and then executes `$A5 $10`
- **THEN** the cycle total is 8

### Requirement: A rejected byte sequence adds no cycles
When a byte sequence cannot be executed, the processor MUST leave the cycle total unchanged along with the rest of its state.

#### Scenario: Incomplete instruction
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given only the byte `$85`
- **THEN** execution fails
- **AND** the cycle total is 2

#### Scenario: Unimplemented opcode
- **GIVEN** a reset processor
- **WHEN** the processor is given `$A9 $01 $02`
- **THEN** execution fails
- **AND** the cycle total is 0

#### Scenario: Incomplete absolute instruction
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given `$AD $00`
- **THEN** execution fails
- **AND** the cycle total is 2
