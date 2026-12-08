# Spec Delta

## ADDED Requirements

### Requirement: PLOT sets the write cursor
JSR to `$FFED` MUST store X into `$24` and Y into `$25` when X is 0–79 and Y is 0–23. When X is 80 or more, or Y is 24 or more, it MUST leave `$24` and `$25` unchanged. It MUST NOT write glyph or color RAM.

#### Scenario: Center cell
- **GIVEN** a reset computer
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$00`
- **WHEN** the program loads X=`$21` Y=`$0B`, JSRs `$FFED`, then RTS from `$0C00`
- **THEN** memory `$24` is `$21`
- **AND** memory `$25` is `$0B`
- **AND** memory `$0400` is `$00`

#### Scenario: Out of range leaves the cursor
- **GIVEN** a reset computer
- **AND** memory `$24` is `$05`
- **AND** memory `$25` is `$06`
- **WHEN** the program loads X=`$50` Y=`$0B`, JSRs `$FFED`, then RTS from `$0C00`
- **THEN** memory `$24` is `$05`
- **AND** memory `$25` is `$06`
