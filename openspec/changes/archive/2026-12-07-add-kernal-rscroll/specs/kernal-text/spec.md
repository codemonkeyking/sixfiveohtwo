# Spec Delta

## ADDED Requirements

### Requirement: RSCROLL moves the page down one row
JSR to `$FFD5` MUST copy glyph rows 0–22 onto 1–23 and the matching color bytes, then fill row 0 with `$20` and packed color `$26`. It MUST NOT write `$0B80` or `$DF80`.

#### Scenario: Top row becomes row 1
- **GIVEN** a computer
- **AND** glyph `$41` color `$70` at row 0 column 0
- **AND** glyph `$42` color `$12` at row 22 column 0
- **AND** memory `$26` is `$07`
- **AND** memory `$0B80` is `$AA`
- **WHEN** the program JSRs `$FFD5` then RTS from `$0C00`
- **THEN** memory `$0450` is `$41`
- **AND** memory `$D850` is `$70`
- **AND** memory `$0B30` is `$42`
- **AND** memory `$0400` is `$20`
- **AND** memory `$D800` is `$07`
- **AND** memory `$0B80` is `$AA`
