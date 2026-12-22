# Spec Delta

## MODIFIED Requirements

### Requirement: A refused image changes nothing
The loader MUST refuse an image that writes below `$0A00`, into the shell region `$BB00`–`$C7FF`, or into ROM (`$D000`–`$FFFF`), a segment number above 5, a segment longer than 16 KB, or a file shorter than its records say, with `ENOEXEC` and a message naming the offending address or number. A refused image MUST leave main memory and every overlay slot unchanged.

#### Scenario: Segment number out of range
- **WHEN** an extended image holds segment 6
- **THEN** the load fails with `ENOEXEC` and `overlay 6 has no slot in the store`
- **AND** no memory or bank byte changed

#### Scenario: Image into the shell region
- **WHEN** an image loads at `$BB00`
- **THEN** the load fails with `ENOEXEC` and `writes shell memory at $BB00`
