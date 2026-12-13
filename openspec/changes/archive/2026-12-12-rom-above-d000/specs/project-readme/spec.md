## MODIFIED Requirements

### Requirement: README or docs show the memory map
The project MUST document the 64KiB layout, glyphs `$0400`–`$0B7F`, color indices `$0B80`–`$12FF`, the RGBA table `$1300`–`$16FF`, programs from `$A000`, the I/O page `$D000`–`$D0FF`, and the ROM `$D100`–`$FFFF`.

#### Scenario: Memory map is documented
- **WHEN** a reader looks for where RAM regions live
- **THEN** `docs/memory-map.md` names `$0400`–`$0B7F`, `$0B80`–`$12FF`, `$1300`, `$A000`, `$D000` as the I/O page, and `$D100`–`$FFFF` as ROM
