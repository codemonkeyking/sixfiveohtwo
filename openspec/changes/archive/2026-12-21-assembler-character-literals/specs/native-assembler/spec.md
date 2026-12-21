## ADDED Requirements

### Requirement: Character literals match the host assembler
`asm` MUST accept the same `'c'` literals as the host assembler, with the same values, the same handling of a quoted `;`, and the same rejection of malformed ones, and the image MUST stay byte for byte equal to the host's.

#### Scenario: Same image with literals
- **GIVEN** a source using `LDA #'H'`, `CMP #';'`, `LDX #'"'` and `.byte 'a','z'`
- **WHEN** `asm` assembles it
- **THEN** the image equals the host assembler's bytes

#### Scenario: Malformed literal
- **GIVEN** `LDA #'HI'`
- **WHEN** `asm` assembles it
- **THEN** it prints `file:line: message` and writes no image
