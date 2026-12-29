# Spec Delta

## MODIFIED Requirements

### Requirement: A bank prefix reaches the aux banks
An address written as `n/addr`, where `n` is 0–3, MUST name offset `addr` of aux bank `n`, and `0/addr` MUST name main memory. `n/start.end` MUST dump that bank range with each row starting `n/` and the address, `n/addr` MUST examine one byte, and `n/addr: bytes` MUST deposit into the bank. An address with no prefix MUST stay main memory. A malformed line MUST print `invalid command: ` and the line.

#### Scenario: Dump the text bank
- **GIVEN** text bank `$2000`–`$2001` holds `$48 $49`
- **WHEN** the operator enters `1/2000.2001`
- **THEN** the monitor prints `1/2000: 48 49`

#### Scenario: A dump wraps at the end of the bank
- **GIVEN** bank 2 offsets `$FFF8`–`$FFFF` hold `00`–`07` and `$0000`–`$0001` hold `08 09`
- **WHEN** the operator enters `2/FFF8.0001`
- **THEN** the monitor prints `2/FFF8: 00 01 02 03 04 05 06 07` and then `2/0000: 08 09`

#### Scenario: Deposit into hires page 2
- **WHEN** the operator enters `3/0: 0F`
- **THEN** bank 3 offset 0 is `$0F`
- **AND** main `$0000` is unchanged

#### Scenario: A bad bank is rejected
- **WHEN** the operator enters `4/400`, `1/G`, `1/12345`, `1/0: ZZ` or `1/0:`
- **THEN** the monitor reports an error: `invalid command: ` and the line
- **AND** registers and memory are unchanged

#### Scenario: The host serves no bank request
- **WHEN** the operator enters any bank line
- **THEN** the monitor never yields request 25

## ADDED Requirements

### Requirement: The firmware serves bank lines
Bank lines MUST be served by firmware code with no host request, and MUST NOT change registers or main memory (except `0/` deposits).

#### Scenario: A bank deposit leaves the rest alone
- **WHEN** the operator enters `1/2000: 48`
- **THEN** registers and main memory are unchanged
