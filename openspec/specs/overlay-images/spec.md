# overlay-images Specification

## Purpose

A load image can carry overlay segments, and a 6502 loader places the image through the file device and the memory manager, so the host holds no load logic.

## Requirements

### Requirement: A plain image loads as before
An image of a two-byte little-endian load address followed by bytes MUST load its bytes at that address and give that address as the entry. An image shorter than three bytes MUST fail with `ENOEXEC`.

#### Scenario: Plain image
- **GIVEN** a file `$00 $0A $A9 $01 $60`
- **WHEN** the loader loads it
- **THEN** `$0A00`–`$0A02` hold `$A9 $01 $60` and the entry is `$0A00`

### Requirement: An extended image carries overlay segments
An image whose first two bytes are `$FF $FF` MUST continue with the main load address (2 bytes), main length (2 bytes), the entry address (2 bytes), the main bytes, a segment count (1 byte), and per segment its number (1 byte), length (2 bytes) and bytes. The loader MUST write the main bytes at the load address and each segment to `OverlaySlot(n)` of the overlay store through the memory manager.

#### Scenario: Two segments
- **GIVEN** an extended image with segments 0 and 3
- **WHEN** the loader loads it
- **THEN** bank 3 offset `$0000` holds segment 0 and bank 2 offset `$8000` holds segment 3

### Requirement: A refused image changes nothing
The loader MUST refuse an image that writes below `$0A00`, into the shell region `$BB00`–`$C7FF`, or into ROM (`$D000`–`$FFFF`), a segment number above 5, a segment longer than 16 KB, or a file shorter than its records say, with `ENOEXEC` and a message naming the offending address or number. A refused image MUST leave main memory and every overlay slot unchanged.

#### Scenario: Segment number out of range
- **WHEN** an extended image holds segment 6
- **THEN** the load fails with `ENOEXEC` and `overlay 6 has no slot in the store`
- **AND** no memory or bank byte changed

#### Scenario: Image into the shell region
- **WHEN** an image loads at `$BB00`
- **THEN** the load fails with `ENOEXEC` and `writes shell memory at $BB00`

### Requirement: Host-built images load through the loader
Exec or load of a `.asm` source (with or without `.overlay` sections) or a `.c` source MUST yield the same memory and bank contents as before this change. The host MUST stage the image it builds as the read-only `/dev/image`, which the file device opens but `ls /dev` does not list, and the shell MUST load it through the loader. A binary in the root MUST be loaded from its own path. Native `asm` MUST still refuse `.overlay`.

#### Scenario: Staged image is not writable
- **WHEN** a program opens `/dev/image` for writing
- **THEN** the open fails with `EACCES` (13)

#### Scenario: An overlay program runs
- **GIVEN** the compiled `many.c` with `-overlay`
- **WHEN** it is exec'd from the shell
- **THEN** it prints what it printed before this change
