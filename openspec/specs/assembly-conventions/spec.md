# assembly-conventions Specification

## Purpose

Keeps example and include 6502 sources readable: comments, shared kernal symbols, and named constants instead of bare immediates and addresses.

## Requirements

### Requirement: Example programs include the kernal symbols
Every `.asm` file under `examples/` MUST `.include` `include/kernal.asm` (path relative to that example file) and MUST use those names for kernal JSR targets and kernal zero-page slots instead of repeating the hex.

#### Scenario: Life uses kernal include
- **WHEN** `examples/life.asm` is assembled
- **THEN** it includes `include/kernal.asm`
- **AND** it JSRs `KCLS` rather than `$FFE7`

### Requirement: Example programs name remaining immediates and addresses
Example `.asm` files MUST define `=` names for immediates and memory locations they use besides those in `include/kernal.asm`. Instruction operands MUST use those names, not bare `$nn` / `$nnnn`, except inside the `=` lines themselves.

#### Scenario: Life uses named palette ink
- **WHEN** `examples/life.asm` is assembled
- **THEN** the bright-green panel ink is a named constant, not a bare `#$80` at the use site

### Requirement: Example and include sources are commented
`include/kernal.asm` and each `examples/*.asm` file MUST start with comments that say what the file is for. Each named routine and each data table in an example MUST have a comment that states its role.

#### Scenario: Kernal include header
- **WHEN** a reader opens `include/kernal.asm`
- **THEN** comments list jump-table and zero-page meanings before the `=` lines
