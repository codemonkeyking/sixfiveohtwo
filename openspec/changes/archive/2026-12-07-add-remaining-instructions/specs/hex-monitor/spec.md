# Spec Delta

## ADDED Requirements

### Requirement: GO returns after a deposited JSR
When GO runs a deposited `JSR` whose subroutine ends in `RTS`, then a later `RTS` at the call site, the monitor MUST return as for a GO that never jumped: restore the pre-GO program counter and print processor state.

#### Scenario: GO JSR then RTS then RTS
- **GIVEN** a reset processor
- **AND** memory `$2000` is `$A9`
- **AND** memory `$2001` is `$42`
- **AND** memory `$2002` is `$60`
- **AND** memory `$0800` is `$20`
- **AND** memory `$0801` is `$00`
- **AND** memory `$0802` is `$20`
- **AND** memory `$0803` is `$60`
- **WHEN** the operator enters `G 800`
- **THEN** the accumulator is `$42`
- **AND** the program counter is `$0000`
