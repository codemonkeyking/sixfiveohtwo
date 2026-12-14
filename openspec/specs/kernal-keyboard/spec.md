# kernal-keyboard Specification

## Purpose

Gives 6502 programs and the resident monitor a kernal call that reads one key from the host, in the role of Apple ][ RDKEY.

## Requirements

### Requirement: RDKEY returns the latched key
JSR `$FD0C` MUST return one key in the accumulator with bit 7 clear, then store `$00` at `$27`. When `$27` is `$00` at entry, the key MUST come from the host. RDKEY MUST NOT write the glyph plane or the color plane.

#### Scenario: A host key is returned and the latch clears
- **GIVEN** a computer
- **AND** text bank `$0400` is `$2E`
- **AND** the host has key `$41` waiting
- **WHEN** the program JSRs `$FD0C` and returns
- **THEN** the accumulator is `$41`
- **AND** memory `$27` is `$00`
- **AND** text bank `$0400` is `$2E`

#### Scenario: Bit 7 in the latch is stripped
- **GIVEN** a computer
- **AND** memory `$27` is `$C1`
- **WHEN** the program JSRs `$FD0C` and returns
- **THEN** the accumulator is `$41`
- **AND** memory `$27` is `$00`

#### Scenario: The next call reads a new key
- **GIVEN** a computer
- **AND** the host will supply `$41` and then `$42`
- **WHEN** the program JSRs `$FD0C`, stores A at `$0C10`, JSRs `$FD0C` again, and stores A at `$0C11`
- **THEN** text bank `$0C10` is `$41`
- **AND** text bank `$0C11` is `$42`

### Requirement: RDKEY sits in the kernal image
`$FD0C` MUST be code inside `$F800`–`$FFEF` after the kernal is loaded. Loading that code MUST NOT change `$FFFA`–`$FFFF`.

#### Scenario: Entry is present and vectors stay
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FD0C` is not `$00`
- **AND** memory `$FFFA` is `$AA`
