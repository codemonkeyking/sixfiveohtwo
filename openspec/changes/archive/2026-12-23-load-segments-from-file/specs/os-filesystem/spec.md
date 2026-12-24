# Spec Delta

## MODIFIED Requirements

### Requirement: Loading a program stashes its overlays
Loading an `.asm` program that has overlay segments MUST write each segment from 0 to 5 to the overlay store in aux memory before the program runs, and leave segments 6 to 31 in the image. A load that fails MUST leave main memory and the store unchanged.

#### Scenario: A program with overlays runs
- **GIVEN** a mounted root with an overlay program
- **WHEN** the operator runs it
- **THEN** its output appears

#### Scenario: A failed load leaves the store alone
- **GIVEN** an overlay program that writes firmware
- **WHEN** the operator runs it
- **THEN** the shell reports `writes firmware`
- **AND** the overlay store is unchanged
