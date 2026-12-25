# Spec Delta

## MODIFIED Requirements

### Requirement: The I/O page has a standard-I/O port
The I/O page MUST hold a standard-I/O port at `$D0A0`–`$D0A2`. Reading `$D0A0` MUST return bit 7 set while output is redirected and the hold bit is off, bit 6 set while input is redirected and the hold bit is off, and bit 0 set while the hold bit is on. Storing to `$D0A0` MUST set the hold bit from bit 0 and MUST NOT change the other bits. Without a mounted root, every bit MUST read 0 and stores to `$D0A1` MUST be ignored.

#### Scenario: Nothing is redirected at boot
- **WHEN** `six -root dir` boots
- **THEN** `$D0A0` reads `$00`
