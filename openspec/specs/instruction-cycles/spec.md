# instruction-cycles Specification

## Purpose

Records the clock cycles consumed by instructions that run, so a later simulation can rely on a single running total.

## Requirements

### Requirement: A reset processor has spent zero cycles
A newly created processor MUST report a cycle total of 0.

#### Scenario: Reset total
- **WHEN** a processor is created
- **THEN** its cycle total is 0

### Requirement: Each completed instruction adds its cycle cost
The processor MUST add cycles only for an instruction it completes. The total MUST persist across later executions on the same processor.

#### Scenario: Costs accumulate across instructions and executions
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A9 $42 $85 $10` and then executes `$A5 $10`
- **THEN** the cycle total is 8

### Requirement: Load and store cycle costs
`LDA` immediate (`$A9`) MUST add 2. `LDA` zero page (`$A5`) MUST add 3. `STA` zero page (`$85`) MUST add 3. `LDA` absolute (`$AD`) and `STA` absolute (`$8D`) MUST add 4.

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

#### Scenario: Absolute load costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$AD $00 $20`
- **THEN** the cycle total is 4

#### Scenario: Absolute store costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$8D $00 $20`
- **THEN** the cycle total is 4

### Requirement: Index register load and store cycle costs
`LDX` immediate (`$A2`) and `LDY` immediate (`$A0`) MUST add 2. `LDX` zero page (`$A6`), `LDY` zero page (`$A4`), `STX` zero page (`$86`), and `STY` zero page (`$84`) MUST add 3. `LDX` absolute (`$AE`), `LDY` absolute (`$AC`), `STX` absolute (`$8E`), and `STY` absolute (`$8C`) MUST add 4.

#### Scenario: Immediate LDX costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A2 $00`
- **THEN** the cycle total is 2

#### Scenario: Zero-page STY costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$84 $10`
- **THEN** the cycle total is 3

#### Scenario: Absolute LDY costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$AC $00 $20`
- **THEN** the cycle total is 4

#### Scenario: Incomplete LDX adds no cycles
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given only the byte `$A2`
- **THEN** execution fails
- **AND** the cycle total is 2

### Requirement: Indexed load and store cycle costs
Zero-page indexed load/store (`$B5`, `$95`, `$B4`, `$94`, `$B6`, `$96`) MUST add 4. Indexed indirect (`$A1`, `$81`) MUST add 6. `STA (ind),Y` (`$91`) MUST add 6. `STA` abs,X (`$9D`) and abs,Y (`$99`) MUST add 5. Absolute indexed loads (`$BD`, `$B9`, `$BE`, `$BC`) MUST add 4, plus 1 on a page cross. `LDA (ind),Y` (`$B1`) MUST add 5, plus 1 on a page cross.

#### Scenario: LDA zp,X costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$B5 $00`
- **THEN** the cycle total is 4

#### Scenario: LDA abs,X page cross costs five cycles
- **GIVEN** X is $01
- **WHEN** the processor executes `$BD $FF $20`
- **THEN** the cycle total is 5

#### Scenario: STA abs,X costs five cycles with a page cross
- **GIVEN** X is $01
- **WHEN** the processor executes `$9D $FF $20`
- **THEN** the cycle total is 5

#### Scenario: LDA (ind,X) costs six cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A1 $00`
- **THEN** the cycle total is 6

#### Scenario: Incomplete STA abs,X adds no cycles
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given `$9D $00`
- **THEN** execution fails
- **AND** the cycle total is 2

### Requirement: RTS and BRK cycle costs
`RTS` (`$60`) MUST add 6. `BRK` (`$00`) MUST add 7.

#### Scenario: RTS costs six cycles
- **GIVEN** a reset processor
- **AND** the stack holds a return address
- **WHEN** the processor executes `$60`
- **THEN** the cycle total is 6

#### Scenario: BRK costs seven cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$00`
- **THEN** the cycle total is 7

### Requirement: Compare cycle costs
`CMP` immediate (`$C9`) MUST add 2. `CMP` zero page (`$C5`) MUST add 3.

#### Scenario: Immediate CMP costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$C9 $00`
- **THEN** the cycle total is 2

#### Scenario: Zero-page CMP costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$C5 $10`
- **THEN** the cycle total is 3

### Requirement: Relative branch cycle costs
`BEQ` (`$F0`), `BNE` (`$D0`), `BCC` (`$90`), `BCS` (`$B0`), `BMI` (`$30`), `BPL` (`$10`), `BVC` (`$50`), and `BVS` (`$70`) MUST add 2 when not taken, 3 when taken in the same page, and 4 when taken to a different page.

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

### Requirement: Flag and NOP cycle costs
`CLC` (`$18`), `SEC` (`$38`), `CLV` (`$B8`), and `NOP` (`$EA`) MUST add 2.

#### Scenario: CLC costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$18`
- **THEN** the cycle total is 2

#### Scenario: NOP costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$EA`
- **THEN** the cycle total is 2

### Requirement: Add and subtract cycle costs
`ADC` immediate (`$69`) and `SBC` immediate (`$E9`) MUST add 2. `ADC` zero page (`$65`) and `SBC` zero page (`$E5`) MUST add 3. `ADC` absolute (`$6D`) and `SBC` absolute (`$ED`) MUST add 4.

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

### Requirement: Remaining flag and transfer cycle costs
`CLD` `$D8`, `SED` `$F8`, `CLI` `$58`, `SEI` `$78`, `TAX` `$AA`, `TAY` `$A8`, `TXA` `$8A`, `TYA` `$98`, `TSX` `$BA`, and `TXS` `$9A` MUST add 2.

#### Scenario: SED costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$F8`
- **THEN** the cycle total is 2

#### Scenario: TAX costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$AA`
- **THEN** the cycle total is 2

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

### Requirement: Jump, stack, and RTI cycle costs
`JMP` abs (`$4C`) MUST add 3. `JMP` ind (`$6C`) MUST add 5. `JSR` (`$20`) MUST add 6. `PHA` (`$48`) and `PHP` (`$08`) MUST add 3. `PLA` (`$68`) and `PLP` (`$28`) MUST add 4. `RTI` (`$40`) MUST add 6.

#### Scenario: JMP absolute costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$4C $00 $20`
- **THEN** the cycle total is 3

#### Scenario: JSR costs six cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$20 $00 $20`
- **THEN** the cycle total is 6

#### Scenario: PLA costs four cycles
- **GIVEN** the stack holds `$42`
- **WHEN** the processor executes `$68`
- **THEN** the cycle total is 4

#### Scenario: Incomplete JMP adds no cycles
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given `$4C $00`
- **THEN** execution fails
- **AND** the cycle total is 2

### Requirement: Formatted state shows the cycle total
The formatted processor state MUST include the cycle total as `CYC=` followed by the decimal total.

#### Scenario: State line after an immediate load
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A9 $00`
- **THEN** the formatted state is `A=$00 N=0 Z=1 PC=$0002 CYC=2`

### Requirement: Legal opcodes use NMOS masswerk cycle costs
Every legal documented NMOS opcode MUST add the base cycle count from the MOS 6502 tables published at https://www.masswerk.at/6502/6502_instruction_set.html. Indexed reads marked `*` MUST add 1 when the effective address crosses a page. Relative branches marked `**` MUST add 1 when taken in the same page and 2 when taken across a page. Stores and RMW abs,X MUST NOT add a page-cross extra. On the NMOS processor, 65C02 extra cycles MUST NOT be added.

#### Scenario: Base table matches masswerk
- **WHEN** every legal NMOS opcode is registered
- **THEN** its base cycle cost equals the masswerk NMOS column for that opcode

#### Scenario: Indexed read page cross adds one
- **GIVEN** X is $01
- **WHEN** the processor executes LDA abs,X `$BD $FF $20`
- **THEN** the cycle total is 5

#### Scenario: Taken branch to another page adds two
- **GIVEN** the zero flag is set
- **AND** the program counter is $00FD
- **WHEN** the processor executes `$F0 $01`
- **THEN** the cycle total is 4

#### Scenario: STA abs,X stays five with a page cross
- **GIVEN** X is $01
- **WHEN** the processor executes `$9D $FF $20`
- **THEN** the cycle total is 5

#### Scenario: ASL abs,X stays seven with a page cross
- **GIVEN** X is $01
- **WHEN** the processor executes `$1E $FF $20`
- **THEN** the cycle total is 7

### Requirement: Cycle total is instruction costs not a bus trace
The cycle total MUST be the sum of completed instruction costs from those tables. It MUST NOT model per-cycle bus activity. `BRK` MUST add 7 even when it does not push an interrupt frame. `JMP` indirect MUST add 5 with the NMOS same-page vector wrap, not a 65C02 extra cycle.

#### Scenario: BRK bills seven without a vector fetch
- **GIVEN** a reset processor
- **WHEN** the processor executes `$00`
- **THEN** the cycle total is 7
