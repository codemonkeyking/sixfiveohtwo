# Spec Delta

## ADDED Requirements

### Requirement: Lines that nothing uses are left out
Both assemblers MUST accept `.need` with one or more names. The lines that follow, up to the next `.need` or `.endneed`, MUST be part of the program only when the operand of an instruction other than a branch, or a `.byte`, above the line uses one of the names, and that name has no definition above. A line that is left out MUST define nothing. Both assemblers MUST decide the same.

#### Scenario: A routine that is called
- **GIVEN** `JSR first`, then `.need first` with the routine `first`, then `.need other` with the routine `other`
- **WHEN** `asm` assembles it
- **THEN** the image has `first` and not `other`

#### Scenario: A use that comes too late
- **GIVEN** `.need a` with the routine `a`, and `JSR a` below it
- **WHEN** the source is assembled
- **THEN** the error is `undefined label: a`
