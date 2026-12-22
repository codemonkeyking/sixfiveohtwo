# Spec Delta

## MODIFIED Requirements

### Requirement: Overlay mode
`mcc -overlay file.c` MUST write each function into a segment of at most 16 KB, in a resident part and `.overlay` sections, so that a program larger than the main-memory budget loads and runs. A call between functions in different segments MUST preserve the caller's segment across the call. Without `-overlay` the output MUST be one image as before.

#### Scenario: Calls across segments
- **GIVEN** a root with `examples/mcc/many.c` (150 functions) and an overlay window forced to 2 KB
- **WHEN** the operator compiles it with `-overlay` and runs it
- **THEN** the shell shows `sum 11175`
- **AND** `many.asm` holds an `.overlay 1` line

#### Scenario: A function larger than the window
- **GIVEN** a source with one function whose code exceeds the window
- **WHEN** the operator compiles it with `-overlay`
- **THEN** mcc reports `function too large for an overlay: name`
