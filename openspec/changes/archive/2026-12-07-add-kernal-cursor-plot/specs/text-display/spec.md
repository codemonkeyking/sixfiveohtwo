# Spec Delta

## ADDED Requirements

### Requirement: Hello example centers the greeting
`examples/hello.asm` MUST, after scrolling Lorem off, JSR `$FFED` with column 33 and row 11, then write `Hello, World!` via CHROUT.

#### Scenario: Hello source plots then greets
- **WHEN** a reader opens `examples/hello.asm`
- **THEN** it contains `JSR $FFED` and `Hello, World!`
- **AND** it loads X with 33 and Y with 11 before that JSR
