# kernal-timing Specification

## Purpose

TBD - created by archiving change add-kernal-wait. Update Purpose after archive.

## Requirements

### Requirement: WAIT delays a number of jiffies
JSR `$FCA8` with A = n MUST return after n jiffies of CPU cycles, where one jiffy is 17050 cycles (1,023,000 Hz / 60). Counting from the JSR through the RTS, the routine MUST take at least 17050·n cycles and at most 17050·n + 64. A = 0 MUST return within 64 cycles.

#### Scenario: Three jiffies
- **GIVEN** a computer with kernal loaded
- **WHEN** a program at `$0800` loads A with `$03`, JSRs `$FCA8`, and stops at BRK
- **THEN** the cycles spent from the JSR through the RTS are between 51150 and 51214

#### Scenario: Zero returns at once
- **GIVEN** a computer with kernal loaded
- **WHEN** a program loads A with `$00` and JSRs `$FCA8`
- **THEN** the cycles spent from the JSR through the RTS are at most 64

### Requirement: WAIT leaves state alone
WAIT MUST return with A = `$00` and with X, Y, and the stack pointer as they were at the JSR. It MUST NOT write memory outside the stack, so `$00`–`$FF` and the key latch `$27` keep their values.

#### Scenario: Registers and key latch survive
- **GIVEN** a computer with kernal loaded
- **AND** memory `$27` is `$C1`
- **AND** memory `$C0` is `$5A`
- **WHEN** a program loads X with `$12`, Y with `$34`, A with `$01`, and JSRs `$FCA8`
- **THEN** X is `$12` and Y is `$34`
- **AND** A is `$00`
- **AND** memory `$27` is `$C1`
- **AND** memory `$C0` is `$5A`

### Requirement: WAIT sits in the kernal image
`$FCA8` MUST be code inside `$F800`–`$FFEF` after the kernal is loaded. The WAIT code MUST NOT overlap the code that ends before it or RDKEY at `$FD0C`. Loading it MUST NOT change `$FFFA`–`$FFFF`.

#### Scenario: Entry is present
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FCA8` is not `$00`
- **AND** memory `$FFFA` is `$AA`
