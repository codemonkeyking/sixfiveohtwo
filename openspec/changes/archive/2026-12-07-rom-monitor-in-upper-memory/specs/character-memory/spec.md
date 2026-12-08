# Spec Delta

## MODIFIED Requirements

### Requirement: Kernal text occupies $F800–$FFEF
The map MUST reserve `$F800`–`$FFEF` for kernal text routines. Text-aware user programs MUST still load at `$0C00`. Cursor column `$24`, row `$25`, and packed color `$26` MUST be the kernal zero-page slots. SCROLL MUST be named at `$FFEA`. PLOT MUST be named at `$FFED`. RSCROLL MUST be named at `$FFD5`. The map MUST name `$F000`–`$F7FF` as the monitor, `$FD0C` as RDKEY, `$0200`–`$02FF` as the monitor line buffer, and `$27` as the key latch.

#### Scenario: Program origin stays $0C00
- **WHEN** a reader looks at the memory map
- **THEN** `$0C00` is named for programs and `$F800` is named for kernal text
- **AND** `$FFEA` is named for SCROLL
- **AND** `$FFED` is named for PLOT
- **AND** `$FFD5` is named for RSCROLL
- **AND** `$F000` is named for the monitor
- **AND** `$FD0C` is named for RDKEY
- **AND** `$0200` is named as the monitor line buffer
- **AND** `$27` is named as the key latch
