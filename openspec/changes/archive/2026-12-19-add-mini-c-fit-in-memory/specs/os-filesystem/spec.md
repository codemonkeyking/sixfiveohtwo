## ADDED Requirements

### Requirement: Loading a program stashes its overlays
Loading an `.asm` program that has overlay segments MUST write each segment to the overlay store in aux memory before the program runs, and a load that fails MUST leave main memory and the store unchanged.

#### Scenario: A program with overlays runs
- **GIVEN** a mounted root with an overlay program
- **WHEN** the operator runs it
- **THEN** its output appears

#### Scenario: A failed load leaves the store alone
- **GIVEN** an overlay program that writes firmware
- **WHEN** the operator runs it
- **THEN** the shell reports `writes firmware`
- **AND** the overlay store is unchanged
