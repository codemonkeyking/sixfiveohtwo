## ADDED Requirements

### Requirement: Character literals are numbers
The assembler MUST accept `'c'`, a single printable ASCII character between single quotes, anywhere a number is accepted, with the value of the character's code. It MUST also accept `'`, `;` and `"` as the quoted character, and MUST NOT treat a quoted `;` as a comment start. Any other quoted text MUST fail without writing memory, with the offending text in the message.

#### Scenario: Immediate character
- **GIVEN** `* = $0C00` then `LDA #'H'`
- **WHEN** the source is assembled
- **THEN** memory `$0C00` is `$A9` and `$0C01` is `$48`

#### Scenario: Quoted semicolon
- **GIVEN** `LDA #';' ; note`
- **WHEN** the source is assembled
- **THEN** the operand is `$3B`

#### Scenario: Malformed literal
- **GIVEN** `LDA #'HI'`
- **WHEN** the source is assembled
- **THEN** the assemble fails and memory is unchanged
