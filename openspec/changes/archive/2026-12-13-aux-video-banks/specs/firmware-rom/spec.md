## MODIFIED Requirements

### Requirement: The I/O page holds the soft switches
`$D000`–`$D0FF` MUST be the I/O page. Stores to `$D002`/`$D003` (RAMRD off/on), `$D004`/`$D005` (RAMWRT off/on), and `$D054`/`$D055` (PAGE2 off/on) MUST set those switches. Loads from `$D013`, `$D014`, and `$D01C` MUST return `$80` when RAMRD, RAMWRT, or PAGE2 is on and `$00` when it is off. Loads MUST NOT change a switch. Stores to other I/O-page addresses MUST change nothing. `$D070` holds `BANKSEL` and `$D080`–`$D08A` the memory manager. `$C000`–`$C0FF` MUST be ordinary RAM.

#### Scenario: RAMWRT through the I/O page
- **GIVEN** a computer
- **WHEN** a program stores to `$D005` and then stores `$AA` at `$2000`
- **THEN** bank 2 offset 0 is `$AA`
- **AND** a load from `$D014` returns `$80`

#### Scenario: Reading a switch does not flip it
- **GIVEN** a computer with PAGE2 off
- **WHEN** a program loads from `$D055`
- **THEN** a load from `$D01C` returns `$00`

#### Scenario: $C000 is RAM
- **GIVEN** a computer
- **WHEN** a program stores `$5A` at `$C005`
- **THEN** memory `$C005` is `$5A`
- **AND** RAMWRT is still off
