# real-time-clock Specification

## Purpose

TBD - created by archiving change add-real-time-clock. Update Purpose after archive.

## Requirements

### Requirement: A store snapshots the host time
Storing any value to `RTCSNAP` (`$D0B0`) MUST capture the host's local date and time once. Later loads of `$D0B1`–`$D0B7` MUST return fields of that capture until the next store, however much host time passes.

#### Scenario: Fields stay consistent
- **GIVEN** a host time of 2026-12-31 23:59:59
- **WHEN** a program stores to `$D0B0` and the host time then moves to 2027-01-01 00:00:00
- **THEN** loads of the year, month, day, hour, minute, and second registers still return 2026, 12, 31, 23, 59, 59

### Requirement: The time is seven binary bytes
The registers MUST be, in binary: year low `$D0B1`, year high `$D0B2`, month 1–12 `$D0B3`, day 1–31 `$D0B4`, hour 0–23 `$D0B5`, minute 0–59 `$D0B6`, second 0–59 `$D0B7`.

#### Scenario: A known time
- **GIVEN** a host time of 2026-12-14 09:05:07
- **WHEN** a program stores to `$D0B0` and loads `$D0B1` through `$D0B7`
- **THEN** it reads `$EA $07 $0C $0E $09 $05 $07`

### Requirement: No snapshot reads zero
Before the first store to `$D0B0`, loads of `$D0B0`–`$D0B7` MUST return `$00`. A load of `$D0B0` MUST always return `$00`.

#### Scenario: Read before snapshot
- **WHEN** a program loads `$D0B3` after boot with no store to `$D0B0`
- **THEN** it reads `$00`

### Requirement: The clock is read-only
Stores to `$D0B1`–`$D0B7` MUST be ignored and MUST NOT change the snapshot. Other I/O-page addresses MUST keep their meaning.

#### Scenario: Store to a field
- **GIVEN** a snapshot with hour 9
- **WHEN** a program stores `$17` to `$D0B5`
- **THEN** loading `$D0B5` still reads `$09`
