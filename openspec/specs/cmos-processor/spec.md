# cmos-processor Specification

## Purpose

Lets programs of the host run 65C02 code with its own instructions, cycles and decimal flags, for measurements, while the machine stays an NMOS 6502.

## Requirements

### Requirement: A processor is a 65C02 only on request
A caller MUST be able to create a processor that runs 65C02 code. Without that request, and in the machine, the processor MUST be the NMOS 6502.

#### Scenario: The machine refuses STZ
- **WHEN** the machine runs the byte `$64`
- **THEN** it stops at an unknown opcode as before

#### Scenario: A 65C02 runs STZ
- **GIVEN** a 65C02 with `$FF` at `$10`
- **WHEN** it executes `$64 $10`
- **THEN** `$10` holds `$00` and the flags are unchanged

### Requirement: The 65C02 has its documented instructions
The 65C02 MUST execute the instructions of WDC's W65C02S, the bit instructions `RMB`, `SMB`, `BBR` and `BBS` included. Its unused opcodes MUST do nothing, with their documented lengths. `WAI` and `STP` MUST be refused as unimplemented.

#### Scenario: Opcodes that run
- **WHEN** the opcodes of the 65C02 are counted
- **THEN** 254 execute, and `$CB` and `$DB` are refused

### Requirement: The 65C02 repairs what the NMOS processor got wrong
On the 65C02, `ADC` and `SBC` in decimal mode MUST set N and Z from the result, `JMP` indirect MUST read its high byte from the next page, and an interrupt or `BRK` that pushes a frame MUST clear D.

#### Scenario: Zero in decimal mode
- **GIVEN** a 65C02 with D and C set and A `$99`
- **WHEN** it executes `$69 $00`
- **THEN** A is `$00`, C is set and Z is set

#### Scenario: A vector across a page
- **GIVEN** a 65C02 with `$00` at `$20FF` and `$30` at `$2100`
- **WHEN** it executes `$6C $FF $20`
- **THEN** the program counter is `$3000`

### Requirement: The 65C02 counts its own cycles
`ADC` and `SBC` in decimal mode MUST take one cycle more than otherwise. `JMP` indirect MUST take 6. `ASL`, `LSR`, `ROL` and `ROR` with abs,X MUST take 6, and 7 across a page. `INC` and `DEC` with abs,X MUST take 7.

#### Scenario: A shift within a page
- **GIVEN** a 65C02 with X `$01`
- **WHEN** it executes `$1E $00 $20`
- **THEN** the cycle total is 6

#### Scenario: An increment within a page
- **GIVEN** a 65C02 with X `$01`
- **WHEN** it executes `$FE $00 $20`
- **THEN** the cycle total is 7

### Requirement: The 65C02 passes the tests of others
Klaus Dormann's test of the 65C02's extended opcodes MUST reach its success address `$24F1`. `make functional` MUST fetch it with the NMOS test and fail if it is missing.

#### Scenario: Extended opcodes
- **WHEN** `make functional` runs
- **THEN** the 65C02 stops at `$24F1`

### Requirement: The host assembler takes 65C02 code on request
The host assembler MUST accept the instructions and modes of the 65C02 when its caller asks for them. Otherwise it MUST refuse them as before.

#### Scenario: STZ without a request
- **WHEN** a program of the machine with `STZ $10` is assembled
- **THEN** it is refused with the same message as before

#### Scenario: STZ for a 65C02
- **WHEN** `STZ $10` is assembled for the 65C02
- **THEN** the bytes are `$64 $10`
