# Spec Delta

## MODIFIED Requirements

### Requirement: README names the assembler and kernal
The README MUST name the host assembler, kernal text source, and `examples/lorem.asm`. It MUST name SETCOL, GETCOL, SETPAL, GETPAL, and RND with their JSR addresses. It MUST name `examples/ttt.asm`.

#### Scenario: Assembler in the README
- **WHEN** a reader looks for how to assemble a program
- **THEN** the README names the assembler and `examples/lorem.asm`

#### Scenario: Color kernal in the README
- **WHEN** a reader looks for kernal text I/O
- **THEN** the README names SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, and GETPAL `$FFE1`

#### Scenario: RND and tic-tac-toe in the README
- **WHEN** a reader looks for RND or the game example
- **THEN** the README names RND `$FFE4` and `examples/ttt.asm`
