# Spec Delta

## ADDED Requirements

### Requirement: Both assemblers build the same program
Given the same source, both assemblers MUST write the same bytes to the same addresses and return the same origin and overlay segments.

#### Scenario: Every source in the repository
- **WHEN** both assemble each `.asm` file in the repository
- **THEN** memory, origin and segments are equal for every file

### Requirement: Both assemblers refuse the same source
A source that one assembler refuses MUST be refused by the other with the same error text, and both MUST leave memory as it was.

#### Scenario: Damaged source
- **WHEN** both assemble the same copy of an example with one character changed
- **THEN** both succeed with the same memory, or both fail with the same text

#### Scenario: Include that is not there
- **WHEN** both assemble a file that includes a missing file
- **THEN** the error texts are equal

### Requirement: Both hosts draw the same picture
For the same text bank and hires banks, both MUST give the same terminal text, plain text, cells and glyphs, and a picture of the same size in which every pixel is equal.

#### Scenario: Blended hires page
- **GIVEN** a palette with random alphas and two hires banks with random contents
- **WHEN** both draw the screen
- **THEN** every pixel is equal
