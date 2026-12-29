# Spec Delta

## MODIFIED Requirements

### Requirement: The I/O page holds the soft switches
`$0800`–`$09FF` MUST be the I/O page. Stores to `$0802`/`$0803` (RAMRD off/on), `$0804`/`$0805` (RAMWRT off/on), and `$0854`/`$0855` (PAGE2 off/on) MUST set those switches. Loads from `$0813`, `$0814`, and `$081C` MUST return `$80` when RAMRD, RAMWRT, or PAGE2 is on and `$00` when it is off. Loads MUST NOT change a switch. `$C000`–`$C0FF` MUST be ordinary RAM.

#### Scenario: RAMWRT through the I/O page
- **GIVEN** a computer
- **WHEN** a program stores to `$0805` and then stores `$AA` at `$2000`
- **THEN** bank 2 offset 0 is `$AA`
- **AND** a load from `$0814` returns `$80`

#### Scenario: Reading a switch does not flip it
- **GIVEN** a computer with PAGE2 off
- **WHEN** a program loads from `$0855`
- **THEN** a load from `$081C` returns `$00`

#### Scenario: $C000 is RAM
- **GIVEN** a computer
- **WHEN** a program stores `$5A` at `$C005`
- **THEN** memory `$C005` is `$5A`
- **AND** RAMWRT is still off

## ADDED Requirements

### Requirement: Other addresses of the I/O page change nothing
Stores to I/O-page addresses that hold no switch or register MUST change nothing.

#### Scenario: A store beside the switches
- **GIVEN** a computer with RAMRD, RAMWRT and PAGE2 off
- **WHEN** a program stores `$FF` at `$0806`
- **THEN** loads from `$0813`, `$0814` and `$081C` return `$00`

### Requirement: Registers keep their low byte in the I/O page
Registers MUST keep the low byte they had at `$D000`: `$0870` holds `BANKSEL` and `$0880`–`$088B` the memory manager.

#### Scenario: The bank register
- **WHEN** a program stores 3 at `$0870`
- **THEN** `BANKSEL` is 3
