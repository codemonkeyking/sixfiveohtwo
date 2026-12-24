# Spec Delta

## ADDED Requirements

### Requirement: Segments 6 to 31 stay in the file
The loader MUST accept segments numbered 6 to 31, apply the same length and truncation checks to them, and write none of their bytes to main memory or a bank. Segments 0 to 5 of the same image MUST load as before, in whatever order the records come.

#### Scenario: Bank and file segments mixed
- **GIVEN** an extended image with segments 6, 0 and 31 in that order
- **WHEN** the loader loads it
- **THEN** bank 3 offset `$0000` holds segment 0
- **AND** no other byte of banks 2 and 3 changed

#### Scenario: A truncated file segment
- **WHEN** an extended image ends inside segment 6
- **THEN** the load fails with `ENOEXEC` and `truncated image`
- **AND** no memory or bank byte changed

## MODIFIED Requirements

### Requirement: An extended image carries overlay segments
An image whose first two bytes are `$FF $FF` MUST continue with the main load address (2 bytes), main length (2 bytes), the entry address (2 bytes), the main bytes, a segment count (1 byte), and per segment its number (1 byte), length (2 bytes) and bytes. The loader MUST write the main bytes at the load address and each segment from 0 to 5 to `OverlaySlot(n)` of the overlay store through the memory manager.

#### Scenario: Two segments
- **GIVEN** an extended image with segments 0 and 3
- **WHEN** the loader loads it
- **THEN** bank 3 offset `$0000` holds segment 0 and bank 3 offset `$C000` holds segment 3

### Requirement: A refused image changes nothing
The loader MUST refuse an image that writes below `$0A00`, into the shell region `$BB00`–`$C7FF`, or into ROM (`$D000`–`$FFFF`), a segment number above 31, a segment longer than 16 KB, or a file shorter than its records say, with `ENOEXEC` and a message naming the offending address or number. A refused image MUST leave main memory and every overlay slot unchanged.

#### Scenario: Segment number out of range
- **WHEN** an extended image holds segment 32
- **THEN** the load fails with `ENOEXEC` and `overlay 32 has no slot in the store`
- **AND** no memory or bank byte changed

#### Scenario: Image into the shell region
- **WHEN** an image loads at `$BB00`
- **THEN** the load fails with `ENOEXEC` and `writes shell memory at $BB00`
