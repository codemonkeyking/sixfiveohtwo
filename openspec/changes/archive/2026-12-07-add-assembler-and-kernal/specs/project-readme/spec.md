# Spec Delta

## ADDED Requirements

### Requirement: README names the assembler and kernal
The README MUST name the host assembler, kernal text source, and `examples/lorem.asm`.

#### Scenario: Assembler in the README
- **WHEN** a reader looks for how to assemble a program
- **THEN** the README names the assembler and `examples/lorem.asm`

## MODIFIED Requirements

### Requirement: README describes public layout
The README MUST name `index.js`, `monitor.js`, `cpu.js`, the `cpu/` instruction modules, `text.js`, `display.js`, and the assembler as the public layout.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the session, monitor, processor, instruction modules, text-page helpers, display formatter, and assembler
