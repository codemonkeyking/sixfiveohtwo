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

### Requirement: BCC and BCS branch on carry
`BCC` (`$90`) MUST take the relative branch when carry is clear. `BCS` (`$B0`) MUST take it when carry is set. Both MUST be two bytes, MUST use the same signed-offset target and wrap as BEQ, and MUST NOT change the accumulator, N, Z, carry, or overflow.

#### Scenario: BCC taken
- **GIVEN** carry is clear
- **AND** the program counter is $0800
- **WHEN** the processor executes `$90 $02`
- **THEN** the program counter is $0804

#### Scenario: BCC not taken
- **GIVEN** carry is set
- **AND** the program counter is $0800
- **WHEN** the processor executes `$90 $02`
- **THEN** the program counter is $0802

#### Scenario: BCS taken
- **GIVEN** carry is set
- **AND** the program counter is $0800
- **WHEN** the processor executes `$B0 $02`
- **THEN** the program counter is $0804

### Requirement: BMI and BPL branch on N
`BMI` (`$30`) MUST take the relative branch when N is set. `BPL` (`$10`) MUST take it when N is clear. Both MUST be two bytes, MUST use the same signed-offset target and wrap as BEQ, and MUST NOT change the accumulator, N, Z, carry, or overflow.

#### Scenario: BMI taken
- **GIVEN** the negative flag is set
- **AND** the program counter is $0800
- **WHEN** the processor executes `$30 $02`
- **THEN** the program counter is $0804

#### Scenario: BPL taken
- **GIVEN** the negative flag is clear
- **AND** the program counter is $0800
- **WHEN** the processor executes `$10 $02`
- **THEN** the program counter is $0804

#### Scenario: BPL not taken
- **GIVEN** the negative flag is set
- **AND** the program counter is $0800
- **WHEN** the processor executes `$10 $02`
- **THEN** the program counter is $0802

### Requirement: BVC and BVS branch on overflow
`BVC` (`$50`) MUST take the relative branch when overflow is clear. `BVS` (`$70`) MUST take it when overflow is set. Both MUST be two bytes, MUST use the same signed-offset target and wrap as BEQ, and MUST NOT change the accumulator, N, Z, carry, or overflow.

#### Scenario: BVC taken
- **GIVEN** overflow is clear
- **AND** the program counter is $0800
- **WHEN** the processor executes `$50 $02`
- **THEN** the program counter is $0804

#### Scenario: BVS taken
- **GIVEN** overflow is set
- **AND** the program counter is $0800
- **WHEN** the processor executes `$70 $02`
- **THEN** the program counter is $0804

#### Scenario: BVS not taken
- **GIVEN** overflow is clear
- **AND** the program counter is $0800
- **WHEN** the processor executes `$70 $02`
- **THEN** the program counter is $0802

### Requirement: A relative branch wraps the address space
The branch target MUST wrap at 16 bits, including a negative offset from a low program counter.

#### Scenario: Backward branch wraps
- **GIVEN** the zero flag is set
- **AND** the program counter is $0000
- **WHEN** the processor executes `$F0 $80`
- **THEN** the program counter is $FF82

### Requirement: A missing branch operand leaves state unchanged
When `$F0`, `$D0`, `$90`, `$B0`, `$30`, `$10`, `$50`, or `$70` is given without an operand byte, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: BEQ without operand
- **GIVEN** the program counter is $0800
- **AND** the zero flag is set
- **WHEN** the processor is given only the byte `$F0`
- **THEN** execution fails
- **AND** the program counter is $0800

#### Scenario: BCC without operand
- **GIVEN** the program counter is $0800
- **AND** carry is clear
- **WHEN** the processor is given only the byte `$90`
- **THEN** execution fails
- **AND** the program counter is $0800
