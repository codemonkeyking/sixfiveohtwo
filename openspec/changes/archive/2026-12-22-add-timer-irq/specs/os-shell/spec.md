# Spec Delta

## ADDED Requirements

### Requirement: sleep pauses for whole seconds
`sleep n` MUST return to the prompt after `n` seconds of the cycle clock, for a decimal `n` from 0 through 255, and MUST keep keys typed meanwhile for the shell. Any other argument, or none, MUST print `usage: sleep seconds` and report a nonzero exit status.

#### Scenario: Sleep two seconds
- **WHEN** the operator enters `sleep 2`
- **THEN** the prompt returns after at least 2046000 cycles
- **AND** nothing is printed

#### Scenario: Typed ahead
- **WHEN** the operator enters `sleep 1` and types `ls` and Return before it ends
- **THEN** `ls` runs after the sleep

#### Scenario: Bad argument
- **WHEN** the operator enters `sleep 256` or `sleep x`
- **THEN** the shell prints `usage: sleep seconds`
