# Spec Delta

## MODIFIED Requirements

### Requirement: Kernal text occupies $F800–$FFEF
The map MUST reserve `$F800`–`$FFEF` for kernal text routines. Text-aware user programs MUST load at `$0A00`. Cursor column `$24`, row `$25`, and packed color `$26` MUST be the kernal zero-page slots. The map MUST name `$F000`–`$F7FF` as the monitor, `$FD0C` as RDKEY, `$0200`–`$02FF` as the monitor line buffer, and `$27` as the key latch.

#### Scenario: Program origin stays $0C00
- **WHEN** a reader looks at the memory map
- **THEN** `$0A00` is named for programs and `$F800` is named for kernal text
- **AND** `$FFEA` is named for SCROLL
- **AND** `$FFED` is named for PLOT
- **AND** `$FFD5` is named for RSCROLL
- **AND** `$FFD8` is named for SETCOL
- **AND** `$FFDB` is named for GETCOL
- **AND** `$FFDE` is named for SETPAL
- **AND** `$FFE1` is named for GETPAL
- **AND** `$FFE4` is named for RND
- **AND** `$F000` is named for the monitor
- **AND** `$FD0C` is named for RDKEY
- **AND** `$0200` is named as the monitor line buffer
- **AND** `$27` is named as the key latch
- **AND** `$0A` is named as the palette pointer
- **AND** `$0C` is named as the RND seed

## ADDED Requirements

### Requirement: The map names the kernal entries and their pointers
The map MUST name SCROLL at `$FFEA`, PLOT at `$FFED`, RSCROLL at `$FFD5`, SETCOL at `$FFD8`, GETCOL at `$FFDB`, SETPAL at `$FFDE`, GETPAL at `$FFE1` and RND at `$FFE4`. It MUST name the palette pointer `$0A`/`$0B` and the RND seed `$0C`/`$0D`.

#### Scenario: A pointer has both its bytes
- **WHEN** a reader looks up zero page in the memory map
- **THEN** `$0A`/`$0B` is named as the palette pointer
- **AND** `$0C`/`$0D` is named as the RND seed
