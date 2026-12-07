# relative-branch Specification

## Purpose

Takes or skips a relative branch from the zero flag so a program can loop or fall through after a compare.

## Requirements

### Requirement: BEQ branches when Z is set
`BEQ` (`$F0`) MUST be two bytes. The signed 8-bit operand is added to the address of the following instruction, wrapping at 16 bits. When Z is set, the program counter MUST become that target. When Z is clear, the program counter MUST advance by 2. BEQ MUST NOT change the accumulator, N, Z, or carry.

#### Scenario: BEQ taken
- **GIVEN** the zero flag is set
- **AND** the program counter is $0800
- **WHEN** the processor executes `$F0 $02`
- **THEN** the program counter is $0804
- **AND** the zero flag is set

#### Scenario: BEQ not taken
- **GIVEN** the zero flag is clear
- **AND** the program counter is $0800
- **WHEN** the processor executes `$F0 $02`
- **THEN** the program counter is $0802

### Requirement: BNE branches when Z is clear
`BNE` (`$D0`) MUST be two bytes and MUST use the same relative target as BEQ. When Z is clear, the program counter MUST become that target. When Z is set, the program counter MUST advance by 2. BNE MUST NOT change the accumulator, N, Z, or carry.

#### Scenario: BNE taken
- **GIVEN** the zero flag is clear
- **AND** the program counter is $0800
- **WHEN** the processor executes `$D0 $02`
- **THEN** the program counter is $0804

#### Scenario: BNE not taken
- **GIVEN** the zero flag is set
- **AND** the program counter is $0800
- **WHEN** the processor executes `$D0 $02`
- **THEN** the program counter is $0802

### Requirement: A relative branch wraps the address space
The branch target MUST wrap at 16 bits, including a negative offset from a low program counter.

#### Scenario: Backward branch wraps
- **GIVEN** the zero flag is set
- **AND** the program counter is $0000
- **WHEN** the processor executes `$F0 $80`
- **THEN** the program counter is $FF82

### Requirement: A missing branch operand leaves state unchanged
When `$F0` or `$D0` is given without an operand byte, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: BEQ without operand
- **GIVEN** the program counter is $0800
- **AND** the zero flag is set
- **WHEN** the processor is given only the byte `$F0`
- **THEN** execution fails
- **AND** the program counter is $0800
