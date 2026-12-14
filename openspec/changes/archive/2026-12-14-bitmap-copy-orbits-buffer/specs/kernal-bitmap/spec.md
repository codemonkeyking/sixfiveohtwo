## ADDED Requirements

### Requirement: BCOPY copies the drawing page over the other hires page
JSR `$FFF0` MUST copy offsets 0 through 63999 of the hires bank `BANKSEL` names (bank 2 or 3) onto the other hires bank and RTS, so with `BANKSEL` 3 hires page 2 lands on page 1. It MUST leave the source bank, main memory, and the text bank unchanged. It MUST leave RAMRD, RAMWRT, PAGE2, and `BANKSEL` as they were, and MUST add only its own instructions to the cycle total. When `BANKSEL` does not name bank 2 or 3 it MUST change nothing.

#### Scenario: Page 2 lands on page 1
- **GIVEN** a computer with kernal loaded
- **AND** `BANKSEL` is `$03`
- **AND** bank 3 offsets 0 and 63999 are `$11` and `$22`
- **AND** bank 2 offset 0 is `$FF`
- **WHEN** the program JSRs `$FFF0`
- **THEN** bank 2 offsets 0 and 63999 are `$11` and `$22`
- **AND** bank 3 offsets 0 and 63999 are still `$11` and `$22`

#### Scenario: Page 1 can be saved to page 2
- **GIVEN** a computer with kernal loaded
- **AND** `BANKSEL` is `$02`
- **AND** bank 2 offset 100 is `$33`
- **WHEN** the program JSRs `$FFF0`
- **THEN** bank 3 offset 100 is `$33`

#### Scenario: Other memory and switches are untouched
- **GIVEN** a computer with kernal loaded and `BANKSEL` `$03`
- **WHEN** the program JSRs `$FFF0`
- **THEN** text bank `$0400` is unchanged
- **AND** `BANKSEL` is still `$03`
- **AND** the cycle total grew by under 100

#### Scenario: A text bank selection does nothing
- **GIVEN** `BANKSEL` is `$01` and bank 2 offset 0 is `$FF`
- **WHEN** the program JSRs `$FFF0`
- **THEN** bank 2 offset 0 is still `$FF`
