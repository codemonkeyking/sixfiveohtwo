# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: go65 refuses files that write the I/O page or ROM`
- TO: `### Requirement: `six` refuses files that write the I/O page or ROM`

## MODIFIED Requirements

### Requirement: `six` refuses files that write the I/O page or ROM
`six file.asm` MUST fail with an error naming the first address in `$0800`–`$09FF` or from `$D000` through `$FFFF` that the file would write, MUST leave memory unchanged, and MUST NOT run anything. `L`, `A`, and `RUN` MUST refuse the same addresses.

#### Scenario: A file assembled at $F000
- **WHEN** `six` is given a file with origin `$F000`
- **THEN** it exits with an error naming `$F000`
- **AND** nothing ran

#### Scenario: A file assembled in the I/O page
- **WHEN** `six` is given a file with origin `$0870`
- **THEN** it exits with an error naming `$0870`
- **AND** memory is unchanged
