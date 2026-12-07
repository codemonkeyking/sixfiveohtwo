# Spec Delta

## MODIFIED Requirements

### Requirement: GO returns to the monitor on an unknown opcode
When GO fetches an opcode that has no instruction, it MUST NOT execute that byte. The program counter MUST remain on that address. Earlier instructions in the same GO MUST stand. The monitor MUST print processor state and report the unimplemented opcode.

#### Scenario: GO hits unimplemented opcode $02
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** memory $0802 is $02
- **WHEN** the operator enters `G 800`
- **THEN** the accumulator is $42
- **AND** the program counter is $0802
- **AND** the cycle total is 2
- **AND** the monitor reports unimplemented opcode $02
