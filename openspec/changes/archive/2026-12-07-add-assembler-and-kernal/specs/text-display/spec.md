# Spec Delta

## MODIFIED Requirements

### Requirement: Lorem example writes colored body text
The repository MUST include a runnable example that assembles 6502 source, loads kernal text, fills the text page with Lorem Ipsum (distinct palettes per copy, per-glyph foregrounds only on black background) via CHROUT, then prints the formatted page.

#### Scenario: Example names Lorem
- **WHEN** a reader opens `examples/lorem.asm`
- **THEN** it contains Lorem Ipsum and JSR to the kernal glyph routine
