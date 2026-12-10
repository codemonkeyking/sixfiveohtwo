# Spec Delta

## ADDED Requirements

### Requirement: GO runs after a successful assemble
A source line `GO` or `GO <addr>` MUST NOT emit bytes. After encode succeeds, the assembler MUST GO from `<addr>` if given, else from the last origin (`* =` or `.org`), else `$0C00`. GO MUST use the same `callFromMemory` stop rules as other host GO (RTS, BRK, unknown opcode). A failed assemble MUST NOT execute. Source with no `GO` line MUST only write memory.

#### Scenario: GO after LDA
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `LDA #$42` then `RTS` then `GO` is assembled
- **THEN** the accumulator is `$42`

#### Scenario: GO with address
- **GIVEN** a reset processor
- **WHEN** the source `* = $2000` then `LDA #$07` then `RTS` then `GO $2000` is assembled
- **THEN** the accumulator is `$07`

#### Scenario: Failed assemble does not GO
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `ZZZ` then `GO` is assembled
- **THEN** the assemble fails
- **AND** the accumulator is `$00`
- **AND** memory `$0C00` is `$00`

#### Scenario: No GO line does not execute
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `LDA #$42` then `RTS` is assembled
- **THEN** memory `$0C00` is `$A9`
- **AND** the accumulator is `$00`
