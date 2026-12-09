# Spec Delta

## MODIFIED Requirements

### Requirement: README names the assembler and kernal
The README MUST name the host assembler, kernal text source, and `examples/lorem.asm`. It MUST name SETCOL, GETCOL, SETPAL, and GETPAL with their JSR addresses.

#### Scenario: Assembler in the README
- **WHEN** a reader looks for how to assemble a program
- **THEN** the README names the assembler and `examples/lorem.asm`

#### Scenario: Color kernal in the README
- **WHEN** a reader looks for kernal text I/O
- **THEN** the README names SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, and GETPAL `$FFE1`
