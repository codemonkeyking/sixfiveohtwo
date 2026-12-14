## MODIFIED Requirements

### Requirement: README names the text page
The README MUST state that an 80×24 packed glyph-and-color page occupies text bank `$0400`–`$12FF` (aux bank 1) and MUST name `internal/text` as the host helpers for that page.

#### Scenario: Text page in the README
- **WHEN** a reader looks for where screen memory lives
- **THEN** the README names text bank `$0400`–`$12FF` and `internal/text`

### Requirement: README or docs show the memory map
The project MUST document the 64KiB main layout and the three aux banks: OS buffers `$0400`–`$07FF`, programs from `$0800`, the I/O page `$D000`–`$D0FF` with `BANKSEL` `$D070`, and the ROM `$D100`–`$FFFF` in main; glyphs `$0400`–`$0B7F`, colors `$0B80`–`$12FF`, and the RGBA table `$1300`–`$16FF` in bank 1; hires page 1 in bank 2 and page 2 in bank 3.

#### Scenario: Memory map is documented
- **WHEN** a reader looks for where RAM regions live
- **THEN** `docs/memory-map.md` names `$0800` for programs, `$D000` as the I/O page, and `$D100`–`$FFFF` as ROM
- **AND** it names bank 1 `$0400`–`$0B7F`, `$0B80`–`$12FF`, and `$1300`, and banks 2 and 3 as the hires pages

### Requirement: README names bitmap kernal entries
The README MUST name TEXT `$FFC0`, GRAPH `$FFC3`, BCLS `$FFC6`, and HPLOT `$FFC9`. It MUST name the two 320×200 8 bpp hires pages in aux banks 2 and 3, IIe-style RAMWRT, `BANKSEL`, and `PAGE2` as the shown page.

#### Scenario: Bitmap in the README
- **WHEN** a reader looks for kernal graphics
- **THEN** the README names GRAPH `$FFC3`, the hires pages in aux banks 2 and 3, and `BANKSEL`
