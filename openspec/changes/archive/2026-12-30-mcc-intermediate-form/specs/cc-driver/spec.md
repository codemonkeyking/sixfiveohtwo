# Spec Delta

## ADDED Requirements

### Requirement: -65c02 writes assembly for the 65C02
`cc -S -65c02 file.c` MUST leave assembly for the 65C02. Without `-S`, `-65c02` MUST be a usage error that writes nothing, because `asm` and the machine have no 65C02.

#### Scenario: Assembly only
- **WHEN** the operator enters `cc -S -65c02 hi.c`
- **THEN** `hi.asm` is what `mcc -65c02` writes

#### Scenario: A whole build
- **WHEN** the operator enters `cc -65c02 -o hi hi.c`
- **THEN** a usage line appears and neither `hi` nor `.hi.asm` is written
