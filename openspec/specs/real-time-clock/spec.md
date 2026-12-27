# real-time-clock Specification

## Purpose

Registers of the I/O page that give programs the date and time of the host.

## Requirements

### Requirement: A store snapshots the host time
Storing any value to `RTCSNAP` (`$08B0`) MUST capture the host's local date and time once. Later loads of `$08B1`–`$08B7` MUST return fields of that capture until the next store, however much host time passes.

#### Scenario: Fields stay consistent
- **GIVEN** a host time of 2026-12-31 23:59:59
- **WHEN** a program stores to `$08B0` and the host time then moves to 2027-01-01 00:00:00
- **THEN** loads of the year, month, day, hour, minute, and second registers still return 2026, 12, 31, 23, 59, 59

### Requirement: The time is seven binary bytes
The registers MUST be, in binary: year low `$08B1`, year high `$08B2`, month 1–12 `$08B3`, day 1–31 `$08B4`, hour 0–23 `$08B5`, minute 0–59 `$08B6`, second 0–59 `$08B7`.

#### Scenario: A known time
- **GIVEN** a host time of 2026-12-14 09:05:07
- **WHEN** a program stores to `$08B0` and loads `$08B1` through `$08B7`
- **THEN** it reads `$EA $07 $0C $0E $09 $05 $07`

### Requirement: No snapshot reads zero
Before the first store to `$08B0`, loads of `$08B0`–`$08B7` MUST return `$00`. A load of `$08B0` MUST always return `$00`.

#### Scenario: Read before snapshot
- **WHEN** a program loads `$08B3` after boot with no store to `$08B0`
- **THEN** it reads `$00`

### Requirement: The clock is read-only
Stores to `$08B1`–`$08B7` MUST be ignored and MUST NOT change the snapshot. Other I/O-page addresses MUST keep their meaning.

#### Scenario: Store to a field
- **GIVEN** a snapshot with hour 9
- **WHEN** a program stores `$17` to `$08B5`
- **THEN** loading `$08B5` still reads `$09`
