# Spec Delta

## MODIFIED Requirements

### Requirement: Far calls spare the hardware stack
A call from one overlay segment to another MUST take no more bytes of the 6502's stack than a plain call. The caller's address and segment MUST wait in page `$0300`, which has room for 85 such calls inside one another. One more MUST end the program with status 1 and the message `mcc: too many calls between segments`.

#### Scenario: Deep recursion across segments
- **WHEN** `mcc`, which is split into segments, compiles its own source
- **THEN** it ends, and writes the assembly of the image that ran

#### Scenario: One call too many
- **GIVEN** two functions in segments of their own that call each other
- **WHEN** `main` and 85 of these calls are inside one another
- **THEN** the program prints `mcc: too many calls between segments` and ends with status 1
