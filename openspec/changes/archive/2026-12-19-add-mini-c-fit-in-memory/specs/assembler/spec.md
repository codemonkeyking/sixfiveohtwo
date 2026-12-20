## ADDED Requirements

### Requirement: Overlay segments
`.overlay n` MUST assemble the lines after it at the overlay window address and return their bytes as segment `n` instead of writing main memory, until a `* =` or a bare `.overlay` returns to main memory. Labels in a segment MUST resolve to window addresses. A segment larger than the window MUST fail with `overlay n exceeds the window`, and any error MUST leave memory and the segments unchanged.

#### Scenario: Two segments share the window
- **GIVEN** a source with `.overlay 0` and `.overlay 1` sections that start at the same label address
- **WHEN** it is assembled
- **THEN** main memory holds neither section
- **AND** the result holds two segments of the bytes given

#### Scenario: A segment that is too large
- **GIVEN** a segment of more than 20480 bytes
- **WHEN** it is assembled
- **THEN** the assembler reports `overlay 0 exceeds the window`
