# Spec Delta

## ADDED Requirements

### Requirement: RSCROLL example moves numbered rows down
The repository MUST include a runnable example that CLS, writes numbered rows, JSRs `$FFD5` with BRK between frames, and reprints the formatted page.

#### Scenario: Example names RSCROLL
- **WHEN** a reader opens `examples/rscroll.asm`
- **THEN** it contains `JSR $FFD5`

## MODIFIED Requirements

### Requirement: Hello example centers the greeting
`examples/hello.asm` MUST, after scrolling Lorem off, JSR `$FFED` with column 33 and row 11, write `Hello, World!` via CHROUT, then JSR `$FFD5` twelve times so the greeting sits on row 23.

#### Scenario: Hello source plots then greets
- **WHEN** a reader opens `examples/hello.asm`
- **THEN** it contains `JSR $FFED` and `Hello, World!`
- **AND** it loads X with 33 and Y with 11 before that JSR
- **AND** it contains `JSR $FFD5`
