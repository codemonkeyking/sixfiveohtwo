# Spec Delta

## ADDED Requirements

### Requirement: What cannot be encoded is refused
The assembler MUST refuse a mode that the instruction lacks, a value over 255 where a byte goes, and a number over 65535, with the offending text in the message, and MUST leave memory unchanged. The sum of a name and an offset MUST wrap at 16 bits.

#### Scenario: A mode that does not exist
- **WHEN** `STX $1234,X` is assembled
- **THEN** the error is `unknown mnemonic: STX`

#### Scenario: A value over a byte
- **WHEN** `LDA #300` is assembled
- **THEN** the error is `value does not fit a byte: 300`

### Requirement: Addresses only go up
Main memory MUST be written upward from the first origin, or from `$0A00` without one, and not past `$FFFF`. The assembler MUST refuse a source that writes below an address it has written.

#### Scenario: Back over a byte
- **GIVEN** two bytes at `$0B00`
- **WHEN** `* = $0B01` and another byte follow
- **THEN** the error is `origin moves backwards`

#### Scenario: No origin
- **WHEN** `LDA #$01` is assembled
- **THEN** memory `$0A00` is `$A9`
