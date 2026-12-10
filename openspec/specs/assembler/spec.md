# assembler Specification

## Purpose

Lets a host assemble 6502 source with origin, labels, and macros into the 64KiB map so programs can be loaded without hand-entered hex.

## Requirements

### Requirement: Origin and immediate LDA assemble into memory
The assembler MUST honor `* =` or `.org` as the start address. `LDA #` MUST emit the implemented immediate opcode and operand. A sequence that cannot be assembled MUST throw and MUST NOT change memory.

#### Scenario: LDA at $0C00
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `LDA #$42` is assembled
- **THEN** memory `$0C00` is `$A9`
- **AND** memory `$0C01` is `$42`

#### Scenario: Unknown mnemonic leaves memory
- **GIVEN** a reset processor
- **WHEN** the source `* = $0C00` then `ZZZ` is assembled
- **THEN** the assemble fails
- **AND** memory `$0C00` is `$00`

### Requirement: Labels resolve on a forward branch
A label MUST be usable as a branch or jump target defined later in the file. An undefined label MUST throw without writing memory.

#### Scenario: Forward BNE
- **GIVEN** a reset processor
- **WHEN** source at `$0C00` is `BNE done` then `LDA #$00` then `done:` then `RTS`
- **THEN** the BNE operand skips the load
- **AND** after GO from `$0C00` the accumulator is `$00`

### Requirement: Macros expand before encode
`.macro` / `.endmacro` MUST substitute parameters into the body at each invocation. Nested expansion is not required.

#### Scenario: Macro emits LDA
- **GIVEN** a reset processor
- **WHEN** a macro `ldimm val` with body `LDA #val` is invoked as `ldimm $42` at `$0C00`
- **THEN** memory `$0C00` is `$A9`
- **AND** memory `$0C01` is `$42`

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
